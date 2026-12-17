use std::future::Future;

use graphile_worker_database::{DbError, DbExecutorArg, DbParams, Schema};
use graphile_worker_migrations_core::GraphileWorkerMigration;

pub trait MigrationExecuteExt {
    fn execute<'a, E, S>(
        &'a self,
        executor: E,
        schema: S,
    ) -> impl Future<Output = Result<(), DbError>> + 'a
    where
        E: DbExecutorArg + 'a,
        S: Into<Schema> + 'a;
}

impl MigrationExecuteExt for GraphileWorkerMigration {
    async fn execute<'a, E, S>(&'a self, mut executor: E, schema: S) -> Result<(), DbError>
    where
        E: DbExecutorArg + 'a,
        S: Into<Schema> + 'a,
    {
        let schema = schema.into();
        validate_migration_schema(&schema)?;
        for stmt in self.stmts {
            let stmt = stmt.replace(":GRAPHILE_WORKER_SCHEMA", schema.escaped());
            executor.execute(&stmt, DbParams::new()).await?;
        }

        Ok(())
    }
}

// Packaged SQL interpolates schema identifiers inside $$-quoted function bodies.
// Identifier escaping protects PostgreSQL identifiers but cannot escape an outer
// dollar-quoted string.
pub(crate) fn validate_migration_schema(schema: &Schema) -> Result<(), DbError> {
    if schema.escaped().contains("$$") {
        return Err(DbError::new(
            "migration schema name contains the $$ dollar-quote delimiter",
        ));
    }
    Ok(())
}
