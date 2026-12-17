use futures::{FutureExt, StreamExt};
use sqlx::postgres::{PgListener, PgPoolOptions};
use sqlx::{Executor, PgPool};

use super::session::SqlxSession;
use super::transaction::SqlxTransaction;
use crate::{
    escape_identifier, Database, DatabaseDriver, DbError, DbExecutor, DbTransaction, Notification,
    NotificationStream,
};

#[derive(Clone, Debug)]
pub struct SqlxDatabase {
    pub(super) pool: PgPool,
    pub(super) prepared_statements: bool,
}

impl SqlxDatabase {
    /// Wraps a SQLx pool with persistent named statements enabled by default.
    pub fn new(pool: PgPool) -> Self {
        Self {
            pool,
            prepared_statements: true,
        }
    }

    /// Controls persistent named statements for this database and its transactions.
    ///
    /// Enabled by default. Disable for proxies that cannot preserve prepared
    /// statements across transactions. Configure this before using the pool;
    /// existing statements cached by SQLx may otherwise still be reused.
    pub fn with_prepared_statements(mut self, enabled: bool) -> Self {
        self.prepared_statements = enabled;
        self
    }

    /// Borrows the underlying pool for operations outside the database wrapper.
    pub fn pool(&self) -> &PgPool {
        &self.pool
    }
}

impl From<PgPool> for SqlxDatabase {
    fn from(pool: PgPool) -> Self {
        Self::new(pool)
    }
}

impl From<PgPool> for Database {
    fn from(pool: PgPool) -> Self {
        Database::new(SqlxDatabase::new(pool))
    }
}

impl From<&PgPool> for Database {
    fn from(pool: &PgPool) -> Self {
        Database::new(SqlxDatabase::new(pool.clone()))
    }
}

impl From<SqlxDatabase> for Database {
    fn from(database: SqlxDatabase) -> Self {
        Database::new(database)
    }
}

impl From<sqlx::Error> for DbError {
    fn from(error: sqlx::Error) -> Self {
        if let sqlx::Error::Database(database_error) = &error {
            if let Some(code) = database_error.code() {
                return DbError::with_code(error.to_string(), code);
            }
        }

        DbError::new(error.to_string())
    }
}

impl DatabaseDriver for SqlxDatabase {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn begin<'a>(&'a self) -> crate::BoxFuture<'a, Result<DbTransaction, DbError>> {
        Box::pin(async move {
            let tx = self.pool.begin().await?;
            Ok(DbTransaction::new(Box::new(SqlxTransaction::new(
                tx,
                self.prepared_statements,
            ))))
        })
    }

    fn acquire_session(&self) -> crate::BoxFuture<'_, Result<Box<dyn DbExecutor>, DbError>> {
        Box::pin(async move {
            let connection = self.pool.acquire().await.map_err(acquisition_error)?;
            Ok(
                Box::new(SqlxSession::new(connection, self.prepared_statements))
                    as Box<dyn DbExecutor>,
            )
        })
    }

    fn listen<'a>(
        &'a self,
        channel: &'a str,
    ) -> crate::BoxFuture<'a, Result<Option<NotificationStream>, DbError>> {
        self.listen_with_channels(channel, &[])
    }

    fn listen_with_channels<'a>(
        &'a self,
        primary: &'a str,
        additional: &'a [&'a str],
    ) -> crate::BoxFuture<'a, Result<Option<NotificationStream>, DbError>> {
        Box::pin(async move {
            let listen_sql = std::iter::once(primary)
                .chain(additional.iter().copied())
                .map(|channel| format!("LISTEN {}", escape_identifier(channel)))
                .collect::<Vec<_>>()
                .join(";");
            // Subscribe before PgListener takes ownership. SQLx owns the raw
            // socket in after_connect, so cancelling a stalled LISTEN drops it
            // without scheduling PgListener's background UNLISTEN query.
            let listener_pool = PgPoolOptions::new()
                .max_connections(1)
                .acquire_timeout(self.pool.options().get_acquire_timeout())
                .after_connect(move |connection, _| {
                    let listen_sql = listen_sql.clone();
                    Box::pin(async move {
                        connection.execute(sqlx::AssertSqlSafe(listen_sql)).await?;
                        Ok(())
                    })
                })
                // PgListener runs UNLISTEN on drop. A new lease must subscribe again.
                .after_release(|_, _| Box::pin(async { Ok(false) }))
                .connect_lazy_with(self.pool.connect_options().as_ref().clone());
            let mut closed = self.pool.close_event();
            let listener = closed
                .do_until(PgListener::connect_with(&listener_pool))
                .await??;
            let notifications = listener.into_stream().map(|result| {
                result
                    .map(|notification| Notification {
                        channel: notification.channel().to_string(),
                        payload: notification.payload().to_string(),
                    })
                    .map_err(Into::into)
            });
            let stream = notifications.take_until(closed.map(|_| ()));
            Ok(Some(Box::pin(stream) as NotificationStream))
        })
    }
}

/// Acquisition faults happened before sending the caller's SQL.
pub(crate) fn acquisition_error(error: sqlx::Error) -> DbError {
    let code = if matches!(error, sqlx::Error::PoolTimedOut) {
        Some("ETIMEDOUT")
    } else {
        DbError::connection_io_code(&error)
    };
    match code {
        Some(code) => DbError::connection_failure(error.to_string(), code),
        None => DbError::from(error).at_pool_acquisition(),
    }
}
