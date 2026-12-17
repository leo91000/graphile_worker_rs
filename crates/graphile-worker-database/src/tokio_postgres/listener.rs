use std::time::Duration;

use ::tokio_postgres::{AsyncMessage, Client};
use tokio::sync::mpsc::UnboundedSender;
use tokio::task::JoinSet;

use crate::{escape_identifier, DbError, Notification, NotificationStream};

use super::ListenerConfig;

const INITIAL_LISTENER_RECONNECT_DELAY: Duration = Duration::from_millis(50);
const MAX_LISTENER_RECONNECT_DELAY: Duration = Duration::from_secs(5);

pub(super) async fn listen(
    config: Option<ListenerConfig>,
    channels: impl Iterator<Item = &str>,
) -> Result<Option<NotificationStream>, DbError> {
    let Some(config) = config else {
        return Ok(None);
    };

    let sql = channels
        .map(|channel| format!("LISTEN {}", escape_identifier(channel)))
        .collect::<Vec<_>>()
        .join(";");
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let listener = connect_listener(&config, &sql, &tx).await?;

    drop(tokio::spawn(run_reconnecting_listener(
        config, sql, tx, listener,
    )));

    let stream = tokio_stream::wrappers::UnboundedReceiverStream::new(rx);

    Ok(Some(Box::pin(stream) as NotificationStream))
}

fn next_reconnect_delay(delay: Duration) -> Duration {
    let doubled = delay.checked_mul(2).unwrap_or(MAX_LISTENER_RECONNECT_DELAY);

    if doubled > MAX_LISTENER_RECONNECT_DELAY {
        MAX_LISTENER_RECONNECT_DELAY
    } else {
        doubled
    }
}

struct ListenerConnection {
    _client: Client,
    task: JoinSet<()>,
}

// TLS connectors need cloning; the no-TLS connector also happens to be Copy.
#[allow(clippy::clone_on_copy)]
async fn connect_listener(
    config: &ListenerConfig,
    listen_sql: &str,
    tx: &UnboundedSender<Result<Notification, DbError>>,
) -> Result<ListenerConnection, DbError> {
    // The no-TLS connector is Copy; both TLS connectors require cloning.
    #[allow(clippy::clone_on_copy)]
    let tls = config.tls.clone();
    let (client, connection) = config.config.connect(tls).await?;
    let tx = tx.clone();
    let mut task = JoinSet::new();

    task.spawn(async move {
        let mut connection = Box::pin(connection);

        while let Some(message) =
            std::future::poll_fn(|cx| connection.as_mut().poll_message(cx)).await
        {
            let item = match message {
                Ok(AsyncMessage::Notification(notification)) => Ok(Notification {
                    channel: notification.channel().to_string(),
                    payload: notification.payload().to_string(),
                }),
                Ok(AsyncMessage::Notice(_)) => continue,
                Ok(_) => continue,
                Err(_) => break,
            };

            if tx.send(item).is_err() {
                break;
            }
        }
    });

    client.batch_execute(listen_sql).await?;

    Ok(ListenerConnection {
        _client: client,
        task,
    })
}

async fn run_reconnecting_listener(
    config: ListenerConfig,
    listen_sql: String,
    tx: UnboundedSender<Result<Notification, DbError>>,
    mut listener: ListenerConnection,
) {
    let mut reconnect_delay = INITIAL_LISTENER_RECONNECT_DELAY;

    loop {
        tokio::select! {
            _ = tx.closed() => return,
            _ = listener.task.join_next() => {}
        }

        loop {
            tokio::select! {
                _ = tx.closed() => return,
                _ = tokio::time::sleep(reconnect_delay) => {}
            }

            let result = tokio::select! {
                _ = tx.closed() => return,
                result = connect_listener(&config, &listen_sql, &tx) => result
            };
            match result {
                Ok(new_listener) => {
                    listener = new_listener;
                    reconnect_delay = INITIAL_LISTENER_RECONNECT_DELAY;
                    break;
                }
                Err(_) => {
                    reconnect_delay = next_reconnect_delay(reconnect_delay);
                }
            }
        }
    }
}
