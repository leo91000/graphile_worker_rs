use super::*;

#[cfg(feature = "driver-sqlx")]
#[tokio::test]
async fn sqlx_driver_satisfies_database_contract() {
    let pool = ::sqlx::PgPool::connect(&database_url()).await.unwrap();
    let sqlx_database = SqlxDatabase::new(pool.clone());

    assert!(fmt::format(format_args!("{sqlx_database:?}")).contains("SqlxDatabase"));
    assert!(!sqlx_database.pool().is_closed());

    let database = Database::from(sqlx_database.clone());
    assert!(database.downcast_ref::<SqlxDatabase>().is_some());

    exercise_database(&database).await;
    exercise_listen(&database, &unique_channel("database_driver_sqlx")).await;

    let from_pool = Database::from(pool.clone());
    exercise_database(&from_pool).await;
    let from_pool_ref = Database::from(&pool);
    exercise_database(&from_pool_ref).await;
}
#[cfg(feature = "driver-tokio-postgres")]
#[tokio::test]
async fn tokio_postgres_driver_satisfies_database_contract() {
    let tokio_database = TokioPostgresDatabase::from_url(&database_url(), 4).unwrap();

    assert!(fmt::format(format_args!("{tokio_database:?}")).contains("TokioPostgresDatabase"));

    let database = Database::from(tokio_database.clone());
    assert!(database.downcast_ref::<TokioPostgresDatabase>().is_some());

    exercise_database(&database).await;
    exercise_listen(&database, &unique_channel("database_driver_tokio")).await;

    let pool_database = TokioPostgresDatabase::new(tokio_database.pool().clone());
    assert!(pool_database
        .listen("without_config")
        .await
        .unwrap()
        .is_none());

    let from_pool = Database::from(tokio_database.pool().clone());
    exercise_executor(&from_pool).await;
}
#[cfg(feature = "driver-tokio-postgres")]
#[tokio::test]
async fn tokio_postgres_cancelling_begin_discards_the_unconfirmed_connection() {
    let database = Database::from(TokioPostgresDatabase::from_url(&database_url(), 1).unwrap());
    let observer = Database::from(TokioPostgresDatabase::from_url(&database_url(), 1).unwrap());
    let backend_pid = |database: Database| async move {
        database
            .fetch_one("select pg_backend_pid() as pid", DbParams::new())
            .await
            .unwrap()
            .try_get::<i32>("pid")
            .unwrap()
    };
    let original_pid = backend_pid(database.clone()).await;

    // Send BEGIN but do not poll its response. A separate connection confirms
    // that PostgreSQL opened the transaction before the caller cancels.
    let mut begin = Box::pin(database.begin());
    assert!(futures::poll!(begin.as_mut()).is_pending());
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let open = observer.fetch_one(
                "select exists(select 1 from pg_stat_activity where pid = $1 and state = 'idle in transaction') as open",
                vec![DbValue::I32(original_pid)].into(),
            ).await.unwrap().try_get::<bool>("open").unwrap();
            if open {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }).await.expect("BEGIN did not reach PostgreSQL");
    drop(begin);

    let replacement_pid = tokio::time::timeout(Duration::from_secs(5), backend_pid(database))
        .await
        .expect("pool did not replace the discarded connection");
    assert_ne!(
        replacement_pid, original_pid,
        "the pool reused a connection with an unconfirmed transaction"
    );
}

#[cfg(feature = "driver-tokio-postgres")]
#[tokio::test]
async fn tokio_postgres_listener_reconnects_after_connection_loss() {
    exercise_listener_reconnect(false).await;
}

#[cfg(feature = "driver-tokio-postgres")]
#[tokio::test]
async fn tokio_postgres_listener_resubscribes_to_every_channel_after_connection_loss() {
    exercise_listener_reconnect(true).await;
}

#[cfg(feature = "driver-tokio-postgres")]
async fn exercise_listener_reconnect(multiple_channels: bool) {
    let channel = unique_channel("database_driver_tokio_reconnect");
    let additional = unique_channel("database_driver_tokio_second");
    let channels: &[&str] = if multiple_channels {
        &[&additional]
    } else {
        &[]
    };
    let application_name = unique_channel("database_driver_tokio_listener");
    let listen_query = std::iter::once(channel.as_str())
        .chain(channels.iter().copied())
        .map(|channel| {
            format!(
                "LISTEN {}",
                graphile_worker_database::escape_identifier(channel)
            )
        })
        .collect::<Vec<_>>()
        .join(";");
    let mut config = database_url().parse::<tokio_postgres::Config>().unwrap();
    config.application_name(&application_name);
    let tokio_database = TokioPostgresDatabase::from_config(config, 4).unwrap();
    let database = Database::from(tokio_database);

    let mut stream = if multiple_channels {
        database.listen_with_channels(&channel, channels).await
    } else {
        database.listen(&channel).await
    }
    .unwrap()
    .expect("driver should support notifications");

    let first_pid =
        wait_for_tokio_postgres_listener_pid(&database, &application_name, &listen_query, None)
            .await;

    notify(&database, &channel, "before-reconnect").await;
    expect_notification(&mut stream, &channel, "before-reconnect").await;

    let terminated = database
        .fetch_one(
            "select pg_terminate_backend($1) as terminated",
            DbParams::from(vec![DbValue::I32(first_pid)]),
        )
        .await
        .unwrap();
    assert!(terminated.try_get::<bool>("terminated").unwrap());

    let _second_pid = wait_for_tokio_postgres_listener_pid(
        &database,
        &application_name,
        &listen_query,
        Some(first_pid),
    )
    .await;

    notify(&database, &channel, "after-reconnect").await;
    expect_notification(&mut stream, &channel, "after-reconnect").await;
    if multiple_channels {
        notify(&database, &additional, "second-channel").await;
        expect_notification(&mut stream, &additional, "second-channel").await;
    }
}

/// Verifies the opt-out against server prepared statements in both query paths.
#[cfg(feature = "driver-sqlx")]
#[tokio::test]
async fn sqlx_can_disable_persistent_statements_including_transactions() {
    use ::sqlx::Row;
    for enabled in [true, false] {
        let pool = ::sqlx::postgres::PgPoolOptions::new()
            .max_connections(1)
            .connect(&database_url())
            .await
            .unwrap();
        let database =
            Database::from(SqlxDatabase::new(pool.clone()).with_prepared_statements(enabled));
        let sql = "select $1::int as upstream_prepared_statement_test";
        database
            .execute(sql, vec![DbValue::I32(1)].into())
            .await
            .unwrap();
        let row = database
            .fetch_one(sql, vec![DbValue::I32(2)].into())
            .await
            .unwrap();
        assert_eq!(
            row.try_get::<i32>("upstream_prepared_statement_test")
                .unwrap(),
            2
        );
        let tx = database.begin().await.unwrap();
        let tx_sql = "select $1::int as upstream_transaction_statement_test";
        tx.execute(tx_sql, vec![DbValue::I32(3)].into())
            .await
            .unwrap();
        let row = tx
            .fetch_one(tx_sql, vec![DbValue::I32(4)].into())
            .await
            .unwrap();
        assert_eq!(
            row.try_get::<i32>("upstream_transaction_statement_test")
                .unwrap(),
            4
        );
        tx.commit().await.unwrap();
        let rows = ::sqlx::raw_sql("select count(*)::int as count from pg_prepared_statements where statement like 'select $1::int as upstream_%_test'")
            .fetch_all(&pool).await.unwrap();
        assert_eq!(rows[0].get::<i32, _>("count"), if enabled { 2 } else { 0 });
        pool.close().await;
    }
}

#[cfg(feature = "driver-tokio-postgres")]
#[tokio::test]
async fn tokio_postgres_cancels_stalled_listener_setup() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::{TcpListener, TcpStream};
    use tokio::sync::oneshot;

    let create_database =
        |url: String| Database::from(TokioPostgresDatabase::from_url(&url, 1).unwrap());
    let observer = create_database(database_url());
    let channel = unique_channel("stalled_listener");
    let listen_sql = format!(
        "LISTEN {}",
        graphile_worker_database::escape_identifier(&channel)
    );
    let mut upstream = url::Url::parse(&database_url()).unwrap();
    let host = upstream.host_str().unwrap().to_string();
    let port = upstream.port().unwrap_or(5432);
    upstream
        .query_pairs_mut()
        .append_pair("application_name", &channel);
    let application_name = channel.clone();
    let proxy = TcpListener::bind("127.0.0.1:0").await.unwrap();
    // Keep localhost as the TLS certificate name in the TLS-only CI fixture.
    if host != "localhost" {
        upstream.set_host(Some("127.0.0.1")).unwrap();
    }
    upstream
        .set_port(Some(proxy.local_addr().unwrap().port()))
        .unwrap();
    let (listen_seen, pending) = oneshot::channel();
    let bridge = tokio::spawn(async move {
        let (client, _) = proxy.accept().await.unwrap();
        let server = TcpStream::connect((host.as_str(), port)).await.unwrap();
        let (mut client_read, mut client_write) = client.into_split();
        let (mut server_read, mut server_write) = server.into_split();
        let relay_responses = async {
            let mut bytes = [0; 4096];
            loop {
                let read = server_read.read(&mut bytes).await.unwrap();
                assert_ne!(read, 0, "server closed before replying to LISTEN");
                let row = observer.fetch_one(
                    "SELECT EXISTS(SELECT 1 FROM pg_stat_activity WHERE query = $1 AND application_name = $2) AS listening",
                    vec![DbValue::Text(listen_sql.clone()), DbValue::Text(application_name.clone())].into(),
                ).await.unwrap();
                if row.try_get::<bool>("listening").unwrap() {
                    listen_seen.send(()).unwrap();
                    // Keep the response and socket open until the client disconnects.
                    std::future::pending::<()>().await;
                    return;
                }
                client_write.write_all(&bytes[..read]).await.unwrap();
            }
        };
        tokio::select! {
            _ = relay_responses => unreachable!(),
            result = tokio::io::copy(&mut client_read, &mut server_write) => {
                result.expect("client relay failed");
            }
        }
    });

    let database = create_database(upstream.to_string());
    let mut listen = Box::pin(database.listen(&channel));
    tokio::time::timeout(Duration::from_secs(5), async {
        tokio::select! {
            result = &mut listen => panic!("LISTEN finished before the proxy stalled it: {:?}", result.err()),
            observed = pending => observed.unwrap(),
        }
    }).await.expect("LISTEN request did not reach the proxy");
    drop(listen);
    tokio::time::timeout(Duration::from_secs(5), bridge)
        .await
        .expect("cancellation retained the stalled listener socket")
        .unwrap();
}

#[cfg(feature = "driver-sqlx")]
#[tokio::test]
async fn sqlx_listener_resubscribes_to_every_channel_after_socket_loss() {
    use tokio::net::{TcpListener, TcpStream};
    use tokio::sync::oneshot;

    let mut url = url::Url::parse(&database_url()).unwrap();
    let host = url.host_str().unwrap().to_string();
    let port = url.port().unwrap_or(5432);
    let proxy = TcpListener::bind("127.0.0.1:0").await.unwrap();
    url.set_host(Some("127.0.0.1")).unwrap();
    url.set_port(Some(proxy.local_addr().unwrap().port()))
        .unwrap();
    let (disconnect, disconnected) = oneshot::channel();
    let (reconnected, connection_accepted) = oneshot::channel();
    let bridge = tokio::spawn(async move {
        let (mut client, _) = proxy.accept().await.unwrap();
        let mut server = TcpStream::connect((host.as_str(), port)).await.unwrap();
        tokio::select! {
            result = tokio::io::copy_bidirectional(&mut client, &mut server) => {
                panic!("unexpected initial disconnect: {result:?}");
            }
            result = disconnected => result.unwrap(),
        }
        drop((client, server));

        let (mut client, _) = proxy.accept().await.unwrap();
        let mut server = TcpStream::connect((host.as_str(), port)).await.unwrap();
        reconnected.send(()).unwrap();
        let _ = tokio::io::copy_bidirectional(&mut client, &mut server).await;
    });

    let sender = ::sqlx::PgPool::connect(&database_url()).await.unwrap();
    let pool = ::sqlx::PgPool::connect_lazy(url.as_str()).unwrap();
    let database = Database::from(&pool);
    let primary = unique_channel("sqlx_reconnect");
    let additional = unique_channel("sqlx_reconnect_additional");
    let mut stream = database
        .listen_with_channels(&primary, &[&additional])
        .await
        .unwrap()
        .unwrap();
    disconnect.send(()).unwrap();
    let notify_on_reconnect = async {
        connection_accepted.await.unwrap();
        loop {
            for channel in [&primary, &additional] {
                ::sqlx::query("SELECT pg_notify($1, 'reconnected')")
                    .bind(channel)
                    .execute(&sender)
                    .await
                    .unwrap();
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    let receive_both = async {
        let mut seen = std::collections::BTreeSet::new();
        while seen.len() < 2 {
            let item = stream.next().await.unwrap().unwrap();
            assert_eq!(item.payload, "reconnected");
            seen.insert(item.channel);
        }
        assert_eq!(seen, [primary.clone(), additional.clone()].into());
    };
    tokio::time::timeout(Duration::from_secs(5), async {
        tokio::select! {
            _ = receive_both => {},
            _ = notify_on_reconnect => unreachable!(),
        }
    })
    .await
    .expect("SQLx did not resubscribe to both channels");
    drop(stream);
    pool.close().await;
    sender.close().await;
    bridge.abort();
}

#[cfg(feature = "driver-sqlx")]
#[tokio::test]
async fn sqlx_listener_preserves_server_errors_for_every_channel() {
    let pool = ::sqlx::PgPool::connect(&database_url()).await.unwrap();
    let database = Database::from(&pool);
    for (primary, additional) in [("", &[][..]), ("valid", &[""][..])] {
        let error = tokio::time::timeout(
            Duration::from_secs(5),
            database.listen_with_channels(primary, additional),
        )
        .await
        .expect("subscription failure must bypass the acquisition retry loop")
        .err()
        .expect("empty channel must fail");
        assert_eq!(error.code(), Some("42601"));
        assert!(error
            .to_string()
            .contains("zero-length delimited identifier"));
    }
    pool.close().await;
}

#[cfg(feature = "driver-sqlx")]
#[tokio::test]
async fn sqlx_listener_uses_the_pool_budget_and_initialization_policy() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    let initialized = Arc::new(AtomicUsize::new(0));
    let checked = Arc::new(AtomicUsize::new(0));
    let pool = ::sqlx::postgres::PgPoolOptions::new()
        .max_connections(1)
        .after_connect({
            let initialized = initialized.clone();
            move |connection, _| {
                initialized.fetch_add(1, Ordering::SeqCst);
                Box::pin(async move {
                    ::sqlx::query("SET application_name = 'listener_policy'")
                        .execute(connection)
                        .await?;
                    Ok(())
                })
            }
        })
        .before_acquire({
            let checked = checked.clone();
            move |connection, _| {
                checked.fetch_add(1, Ordering::SeqCst);
                Box::pin(async move {
                    ::sqlx::query_scalar(
                        "SELECT current_setting('application_name') = 'listener_policy'",
                    )
                    .fetch_one(connection)
                    .await
                })
            }
        })
        .connect(&database_url())
        .await
        .unwrap();
    assert_eq!(initialized.load(Ordering::SeqCst), 1);
    let database = Database::from(&pool);
    let listener = database
        .listen(&unique_channel("pool_policy"))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        initialized.load(Ordering::SeqCst),
        1,
        "listener must reuse the admitted session"
    );
    assert!(checked.load(Ordering::SeqCst) > 0);
    assert!(
        tokio::time::timeout(Duration::from_millis(100), pool.acquire())
            .await
            .is_err()
    );
    drop(listener);
    let connection = tokio::time::timeout(Duration::from_secs(5), pool.acquire())
        .await
        .unwrap()
        .unwrap();
    drop(connection);
    pool.close().await;
}

#[cfg(feature = "driver-sqlx")]
#[tokio::test]
async fn sqlx_minimum_refill_counts_the_listener_in_the_physical_limit() {
    let observer = ::sqlx::PgPool::connect(&database_url()).await.unwrap();
    let name = unique_channel("listener_refill");
    let options = database_url()
        .parse::<::sqlx::postgres::PgConnectOptions>()
        .unwrap()
        .application_name(&name);
    let pool = ::sqlx::postgres::PgPoolOptions::new()
        .min_connections(2)
        .max_connections(2)
        .idle_timeout(None)
        .max_lifetime(None)
        .connect_with(options)
        .await
        .unwrap();
    let database = Database::from(&pool);
    let channel = unique_channel("refill_channel");
    let mut stream = database.listen(&channel).await.unwrap().unwrap();
    let mut retiring = pool.acquire().await.unwrap();
    let initial: i32 = ::sqlx::query_scalar("SELECT pg_backend_pid()")
        .fetch_one(&mut *retiring)
        .await
        .unwrap();
    // Trigger SQLx's minimum-connection maintenance explicitly. The periodic
    // reaper otherwise uses the idle timeout as its connection deadline too.
    retiring.close_on_drop();
    drop(retiring);
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let gone: bool = ::sqlx::query_scalar(
                "SELECT NOT EXISTS(SELECT FROM pg_stat_activity WHERE pid = $1)",
            )
            .bind(initial)
            .fetch_one(&observer)
            .await
            .unwrap();
            if gone && pool.size() == 2 && pool.num_idle() > 0 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("SQLx did not replace the retired connection");
    let mut lease = pool.acquire().await.unwrap();
    let replacement: i32 = ::sqlx::query_scalar("SELECT pg_backend_pid()")
        .fetch_one(&mut *lease)
        .await
        .unwrap();
    assert_ne!(replacement, initial);
    let count: i64 =
        ::sqlx::query_scalar("SELECT count(*) FROM pg_stat_activity WHERE application_name = $1")
            .bind(&name)
            .fetch_one(&observer)
            .await
            .unwrap();
    assert_eq!(
        count, 2,
        "listener and application connections must fit the limit"
    );
    ::sqlx::query("SELECT pg_notify($1, 'refilled')")
        .bind(channel)
        .execute(&observer)
        .await
        .unwrap();
    let notification = tokio::time::timeout(Duration::from_secs(5), stream.next())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert_eq!(notification.payload, "refilled");
    drop(lease);
    drop(stream);
    pool.close().await;
    observer.close().await;
}

#[cfg(feature = "driver-sqlx")]
#[tokio::test]
async fn sqlx_listener_keeps_all_channels_when_release_resets_the_session() {
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    };
    for reset_on in [1, 2] {
        let releases = Arc::new(AtomicUsize::new(0));
        let released = releases.clone();
        let pool = ::sqlx::postgres::PgPoolOptions::new()
            .after_release(move |connection, _| {
                let count = released.fetch_add(1, Ordering::SeqCst) + 1;
                Box::pin(async move {
                    if count == reset_on {
                        ::sqlx::query("UNLISTEN missing_channel")
                            .execute(connection)
                            .await?;
                    }
                    Ok(true)
                })
            })
            .connect(&database_url())
            .await
            .unwrap();
        let database = Database::from(&pool);
        let mut stream = database
            .listen_with_channels("kept_channel", &["missing_channel"])
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            releases.load(Ordering::SeqCst),
            0,
            "no handoff after LISTEN"
        );
        for channel in ["kept_channel", "missing_channel"] {
            ::sqlx::query("SELECT pg_notify($1, 'verified')")
                .bind(channel)
                .execute(&pool)
                .await
                .unwrap();
            let item = tokio::time::timeout(Duration::from_secs(3), stream.next())
                .await
                .unwrap()
                .unwrap()
                .unwrap();
            assert_eq!(item.channel, channel);
            assert_eq!(item.payload, "verified");
        }
        drop(stream);
        pool.close().await;
    }
}

/// A closed native client has no SQLSTATE. Only a replay-safe caller gets a delay.
#[cfg(feature = "driver-tokio-postgres")]
#[tokio::test]
async fn tokio_postgres_closed_client_retains_a_return_delay() {
    let database = TokioPostgresDatabase::from_url(&database_url(), 2).unwrap();
    tokio::time::timeout(Duration::from_secs(5), async {
        let client = database.pool().get().await.unwrap();
        let observer = database.pool().get().await.unwrap();
        let pid: i32 = client
            .query_one("select pg_backend_pid()", &[])
            .await
            .unwrap()
            .get(0);
        let terminated: bool = observer
            .query_one("select pg_terminate_backend($1)", &[&pid])
            .await
            .unwrap()
            .get(0);
        assert!(terminated);
        while !client.is_closed() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        let native = client.simple_query("select 1").await.unwrap_err();
        assert!(native.is_closed());
        let error = DbError::from(native);
        assert_eq!(error.code(), None);
        assert!(!error.is_connection_failure());
        let delay = graphile_worker_database::SqlRetryPolicy::delay_for_idempotent_retry(&error, 0)
            .expect("closed client should use connection backoff");
        assert!((Duration::from_millis(1500)..=Duration::from_millis(4500)).contains(&delay));
    })
    .await
    .expect("native client did not observe the closed connection");
}
