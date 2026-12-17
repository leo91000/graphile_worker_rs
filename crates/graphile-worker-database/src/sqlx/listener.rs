use futures::{stream, StreamExt};
use sqlx::postgres::PgListener;
use sqlx::{Executor, PgPool};

use crate::{escape_identifier, DbError, Notification, NotificationStream};

/// Keep a listener within the application pool's connection budget. Pools
/// with a nonzero minimum must track the physical lease for their reaper.
async fn connect(pool: &PgPool, channels: &[String]) -> Result<PgListener, DbError> {
    // A nonzero minimum can refill the parent's physical connections even
    // with a semaphore permit lent to a child. Keep this lease in the parent
    // itself so maintenance also counts it against max_connections.
    if pool.options().get_min_connections() > 0 {
        let mut listener = PgListener::connect_with(pool).await?;
        listener
            .listen_all(channels.iter().map(String::as_str))
            .await?;
        listener.eager_reconnect(false);
        return Ok(listener);
    }

    let listen_sql = channels
        .iter()
        .map(|channel| format!("LISTEN {}", escape_identifier(channel)))
        .collect::<Vec<_>>()
        .join(";");
    // When the pool is already at its physical limit, give the listener a
    // pooled connection's server slot before creating the child pool.
    if pool.size() == pool.options().get_max_connections() {
        pool.acquire().await?.close().await?;
    }
    let child = pool
        .options()
        .clone()
        .min_connections(0)
        .max_connections(1)
        .parent(pool.clone())
        .max_lifetime(None)
        .idle_timeout(None)
        .connect_with(pool.connect_options().as_ref().clone())
        .await?;

    let mut connection = child.acquire().await?;
    // Subscribe outside acquisition. Errors keep their PostgreSQL diagnostics
    // and cancellation closes the socket without waiting for UNLISTEN.
    connection.close_on_drop();
    connection.execute(sqlx::AssertSqlSafe(listen_sql)).await?;
    connection.return_to_pool().await;

    // Keep ownership of the socket while checking the result of the handoff.
    // Cancelling verification must close it without waiting for UNLISTEN.
    let mut verification = child.acquire().await?;
    verification.close_on_drop();
    // A caller-supplied release callback may discard or reset the session.
    // Reject a lost subscription even if unrelated channels are still active.
    let subscribed: bool = sqlx::query_scalar(
        "SELECT NOT EXISTS (
            SELECT channel::name::text FROM unnest($1::text[]) AS requested(channel)
            EXCEPT SELECT pg_catalog.pg_listening_channels()
        )",
    )
    .bind(channels)
    .fetch_one(&mut *verification)
    .await?;
    if !subscribed {
        return Err(DbError::new(
            "listener session lost its subscriptions during pool checkout",
        ));
    }
    verification.return_to_pool().await;
    let mut listener = PgListener::connect_with(&child).await?;
    listener.eager_reconnect(false);
    Ok(listener)
}

pub(super) async fn subscribe(
    pool: &PgPool,
    primary: &str,
    additional: &[&str],
) -> Result<NotificationStream, DbError> {
    let channels = std::iter::once(primary)
        .chain(additional.iter().copied())
        .map(str::to_owned)
        .collect::<Vec<_>>();
    let listener = pool
        .close_event()
        .do_until(connect(pool, &channels))
        .await??;
    let notifications = stream::try_unfold(
        (listener, pool.clone(), channels),
        |(mut listener, pool, channels)| async move {
            loop {
                if let Some(item) = listener.try_recv().await? {
                    let notification = Notification {
                        channel: item.channel().to_owned(),
                        payload: item.payload().to_owned(),
                    };
                    return Ok::<_, DbError>(Some((notification, (listener, pool, channels))));
                }
                // Release the child pool's permit before resubscribing.
                drop(listener);
                listener = connect(&pool, &channels).await?;
            }
        },
    );
    Ok(Box::pin(notifications.take_until(pool.close_event())))
}
