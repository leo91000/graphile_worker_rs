use ::tokio_postgres::{Client, GenericClient, Transaction};
use deadpool_postgres::Pool;

use super::params::{boxed_params, param_refs};
use super::rows::tokio_row_to_db_row;
use super::transaction::PendingClient;
use super::TokioPostgresDatabase;
use crate::{DbError, DbExecutor, DbExecutorArg, DbParams, DbRow};

impl From<::tokio_postgres::Error> for DbError {
    /// Retains server diagnostics and the complete native source for structured inspection.
    fn from(error: ::tokio_postgres::Error) -> Self {
        DbError::tokio_postgres_diagnostic(&error).with_source(error)
    }
}

impl From<deadpool_postgres::PoolError> for DbError {
    /// Preserves backend causes and marks known acquisition-time connection faults.
    fn from(error: deadpool_postgres::PoolError) -> Self {
        let failure = match &error {
            deadpool_postgres::PoolError::Timeout(_) => {
                DbError::connection_failure(error.to_string(), "ETIMEDOUT")
            }
            _ => match DbError::connection_io_code(&error) {
                Some(code) => DbError::connection_failure(error.to_string(), code),
                None => match &error {
                    deadpool_postgres::PoolError::Backend(source) => {
                        DbError::tokio_postgres_diagnostic(source).at_pool_acquisition()
                    }
                    _ => DbError::new(error.to_string()),
                },
            },
        };
        failure.with_source(error)
    }
}

async fn execute_with_client(
    client: &(impl GenericClient + Sync),
    sql: &str,
    params: DbParams,
) -> Result<u64, DbError> {
    let params = boxed_params(params)?;
    let refs = param_refs(&params);
    client.execute(sql, &refs).await.map_err(Into::into)
}

async fn fetch_all_with_client(
    client: &(impl GenericClient + Sync),
    sql: &str,
    params: DbParams,
) -> Result<Vec<DbRow>, DbError> {
    let params = boxed_params(params)?;
    let refs = param_refs(&params);
    let rows = client.query(sql, &refs).await?;
    rows.into_iter().map(tokio_row_to_db_row).collect()
}

async fn execute_with_deadpool_client(
    client: &deadpool_postgres::Client,
    sql: &str,
    params: DbParams,
) -> Result<u64, DbError> {
    let params = boxed_params(params)?;
    let refs = param_refs(&params);
    (**client).execute(sql, &refs).await.map_err(Into::into)
}

async fn fetch_all_with_deadpool_client(
    client: &deadpool_postgres::Client,
    sql: &str,
    params: DbParams,
) -> Result<Vec<DbRow>, DbError> {
    let params = boxed_params(params)?;
    let refs = param_refs(&params);
    let rows = (**client).query(sql, &refs).await?;
    rows.into_iter().map(tokio_row_to_db_row).collect()
}

pub(super) struct TokioPostgresSession(PendingClient);

impl TokioPostgresSession {
    pub(super) fn new(client: deadpool_postgres::Client) -> Self {
        Self(PendingClient(Some(client)))
    }
}

impl DbExecutor for TokioPostgresSession {
    fn execute<'a>(
        &'a self,
        sql: &'a str,
        params: DbParams,
    ) -> crate::BoxFuture<'a, Result<u64, DbError>> {
        Box::pin(execute_with_deadpool_client(self.0.get(), sql, params))
    }

    fn fetch_all<'a>(
        &'a self,
        sql: &'a str,
        params: DbParams,
    ) -> crate::BoxFuture<'a, Result<Vec<DbRow>, DbError>> {
        Box::pin(fetch_all_with_deadpool_client(self.0.get(), sql, params))
    }
}

impl DbExecutor for TokioPostgresDatabase {
    fn execute<'a>(
        &'a self,
        sql: &'a str,
        params: DbParams,
    ) -> crate::BoxFuture<'a, Result<u64, DbError>> {
        Box::pin(async move {
            let client = self.pool.get().await?;
            execute_with_deadpool_client(&client, sql, params).await
        })
    }

    fn fetch_all<'a>(
        &'a self,
        sql: &'a str,
        params: DbParams,
    ) -> crate::BoxFuture<'a, Result<Vec<DbRow>, DbError>> {
        Box::pin(async move {
            let client = self.pool.get().await?;
            fetch_all_with_deadpool_client(&client, sql, params).await
        })
    }
}

impl DbExecutorArg for &Client {
    fn execute<'a>(
        &'a mut self,
        sql: &'a str,
        params: DbParams,
    ) -> crate::BoxFuture<'a, Result<u64, DbError>> {
        Box::pin(async move { execute_with_client(*self, sql, params).await })
    }

    fn fetch_all<'a>(
        &'a mut self,
        sql: &'a str,
        params: DbParams,
    ) -> crate::BoxFuture<'a, Result<Vec<DbRow>, DbError>> {
        Box::pin(async move { fetch_all_with_client(*self, sql, params).await })
    }
}

impl DbExecutorArg for &Transaction<'_> {
    fn execute<'a>(
        &'a mut self,
        sql: &'a str,
        params: DbParams,
    ) -> crate::BoxFuture<'a, Result<u64, DbError>> {
        Box::pin(async move { execute_with_client(*self, sql, params).await })
    }

    fn fetch_all<'a>(
        &'a mut self,
        sql: &'a str,
        params: DbParams,
    ) -> crate::BoxFuture<'a, Result<Vec<DbRow>, DbError>> {
        Box::pin(async move { fetch_all_with_client(*self, sql, params).await })
    }
}

impl DbExecutorArg for &mut Transaction<'_> {
    fn execute<'a>(
        &'a mut self,
        sql: &'a str,
        params: DbParams,
    ) -> crate::BoxFuture<'a, Result<u64, DbError>> {
        Box::pin(async move { execute_with_client(&**self, sql, params).await })
    }

    fn fetch_all<'a>(
        &'a mut self,
        sql: &'a str,
        params: DbParams,
    ) -> crate::BoxFuture<'a, Result<Vec<DbRow>, DbError>> {
        Box::pin(async move { fetch_all_with_client(&**self, sql, params).await })
    }
}

impl DbExecutorArg for &deadpool_postgres::Client {
    fn execute<'a>(
        &'a mut self,
        sql: &'a str,
        params: DbParams,
    ) -> crate::BoxFuture<'a, Result<u64, DbError>> {
        Box::pin(async move { execute_with_deadpool_client(self, sql, params).await })
    }

    fn fetch_all<'a>(
        &'a mut self,
        sql: &'a str,
        params: DbParams,
    ) -> crate::BoxFuture<'a, Result<Vec<DbRow>, DbError>> {
        Box::pin(async move { fetch_all_with_deadpool_client(self, sql, params).await })
    }
}

impl DbExecutorArg for &Pool {
    fn execute<'a>(
        &'a mut self,
        sql: &'a str,
        params: DbParams,
    ) -> crate::BoxFuture<'a, Result<u64, DbError>> {
        Box::pin(async move {
            let client = self.get().await?;
            execute_with_deadpool_client(&client, sql, params).await
        })
    }

    fn fetch_all<'a>(
        &'a mut self,
        sql: &'a str,
        params: DbParams,
    ) -> crate::BoxFuture<'a, Result<Vec<DbRow>, DbError>> {
        Box::pin(async move {
            let client = self.get().await?;
            fetch_all_with_deadpool_client(&client, sql, params).await
        })
    }
}
