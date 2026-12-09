use sqlx::{AssertSqlSafe, Database, Postgres, SqlStr};

use crate::Aggregate;

pub trait StatementsHandler<D>
where
    D: Database,
{
    fn new<A>() -> Self
    where
        A: Aggregate;
    fn table_name(&self) -> &str;
    fn by_aggregate_id(&self) -> &SqlStr;
    fn select_all(&self) -> &SqlStr;
    fn insert(&self) -> &SqlStr;
    fn delete_by_aggregate_id(&self) -> &SqlStr;
}

/// The only dynamic part of the statements is the table name, which comes from `Aggregate::NAME`.
fn sql_str(statement: String) -> SqlStr {
    sqlx::SqlSafeStr::into_sql_str(AssertSqlSafe(statement))
}

#[derive(Clone, Debug)]
pub struct Statements {
    table_name: String,
    select_by_aggregate_id: SqlStr,
    select_all: SqlStr,
    insert: SqlStr,
    delete_by_aggregate_id: SqlStr,
}

impl StatementsHandler<Postgres> for Statements {
    fn new<A>() -> Self
    where
        A: Aggregate,
    {
        let table_name: String = format!("{}_events", A::NAME);

        Self {
            table_name: table_name.clone(),
            select_by_aggregate_id: sql_str(format!(
                include_str!("postgres/statements/select_by_aggregate_id.sql"),
                table_name
            )),
            select_all: sql_str(format!(include_str!("postgres/statements/select_all.sql"), table_name)),
            insert: sql_str(format!(include_str!("postgres/statements/insert.sql"), table_name)),
            delete_by_aggregate_id: sql_str(format!(
                include_str!("postgres/statements/delete_by_aggregate_id.sql"),
                table_name
            )),
        }
    }

    fn table_name(&self) -> &str {
        &self.table_name
    }

    fn by_aggregate_id(&self) -> &SqlStr {
        &self.select_by_aggregate_id
    }

    fn select_all(&self) -> &SqlStr {
        &self.select_all
    }

    fn insert(&self) -> &SqlStr {
        &self.insert
    }

    fn delete_by_aggregate_id(&self) -> &SqlStr {
        &self.delete_by_aggregate_id
    }
}
