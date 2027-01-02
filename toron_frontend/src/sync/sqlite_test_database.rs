use super::{DatabaseError, LocalDatabase, SqlStatement, SqlValue};
use rusqlite::{types::ValueRef, Connection};
use serde_json::{Map, Number, Value};
use std::cell::RefCell;

/// The PowerSync tables as plain SQLite tables, with triggers that record every change of a
/// synchronized table in `ps_crud`, the way PowerSync's views do.
const SCHEMA: &str = "
    CREATE TABLE tasks (id TEXT PRIMARY KEY, owner_id TEXT, title TEXT, description TEXT,
        status TEXT, schedule TEXT, priority TEXT, abandoned_at TEXT, carried_from TEXT,
        triaged_at TEXT, to_deepen_since TEXT, created_at TEXT, updated_at TEXT, deleted_at TEXT);
    CREATE TABLE contributions (id TEXT PRIMARY KEY, task_id TEXT, owner_id TEXT, content TEXT,
        created_at TEXT, updated_at TEXT, deleted_at TEXT);
    CREATE TABLE reminders (id TEXT PRIMARY KEY, owner_id TEXT, task_id TEXT, due_at TEXT,
        shown_at TEXT);
    CREATE TABLE daily_plans (id TEXT PRIMARY KEY, owner_id TEXT, day TEXT,
        top_task_id TEXT, completed_at TEXT,
        created_at TEXT, updated_at TEXT);
    CREATE TABLE upload_failures (id TEXT PRIMARY KEY, table_name TEXT, kind TEXT,
        attempts INTEGER, failed_at TEXT);
    CREATE TABLE ps_crud (id INTEGER PRIMARY KEY AUTOINCREMENT, data TEXT);
    CREATE TRIGGER tasks_insert AFTER INSERT ON tasks BEGIN
        INSERT INTO ps_crud (data) VALUES (json_object('op', 'PUT', 'type', 'tasks', 'id', NEW.id));
    END;
    CREATE TRIGGER tasks_update AFTER UPDATE ON tasks BEGIN
        INSERT INTO ps_crud (data) VALUES (json_object('op', 'PATCH', 'type', 'tasks', 'id', NEW.id));
    END;
    CREATE TRIGGER contributions_insert AFTER INSERT ON contributions BEGIN
        INSERT INTO ps_crud (data)
        VALUES (json_object('op', 'PUT', 'type', 'contributions', 'id', NEW.id));
    END;
    CREATE TRIGGER contributions_update AFTER UPDATE ON contributions BEGIN
        INSERT INTO ps_crud (data)
        VALUES (json_object('op', 'PATCH', 'type', 'contributions', 'id', NEW.id));
    END;
";

/// An in-memory SQLite [`LocalDatabase`] for tests, shaped like the PowerSync database.
pub struct SqliteTestDatabase {
    connection: RefCell<Connection>,
}

impl SqliteTestDatabase {
    /// Opens an empty database with Toron's tables.
    pub fn open() -> Self {
        let connection = Connection::open_in_memory().expect("in-memory SQLite");
        connection.execute_batch(SCHEMA).expect("schema");
        Self {
            connection: RefCell::new(connection),
        }
    }

    /// Runs raw SQL, for test setup.
    pub fn run(&self, sql: &str) {
        self.connection
            .borrow()
            .execute_batch(sql)
            .expect("test SQL");
    }
}

fn to_sql(value: &SqlValue) -> rusqlite::types::Value {
    match value {
        SqlValue::Text(text) => rusqlite::types::Value::Text(text.clone()),
        SqlValue::Integer(number) => rusqlite::types::Value::Integer(*number),
        SqlValue::Null => rusqlite::types::Value::Null,
    }
}

fn to_json(value: ValueRef<'_>) -> Value {
    match value {
        ValueRef::Null | ValueRef::Blob(_) => Value::Null,
        ValueRef::Integer(number) => Value::Number(number.into()),
        ValueRef::Real(number) => Number::from_f64(number).map_or(Value::Null, Value::Number),
        ValueRef::Text(text) => Value::String(String::from_utf8_lossy(text).into_owned()),
    }
}

fn rejected(error: rusqlite::Error) -> DatabaseError {
    DatabaseError::Rejected {
        reason: error.to_string(),
    }
}

impl LocalDatabase for SqliteTestDatabase {
    async fn execute_batch(&self, statements: &[SqlStatement]) -> Result<(), DatabaseError> {
        let mut connection = self.connection.borrow_mut();
        let transaction = connection.transaction().map_err(rejected)?;
        for statement in statements {
            let params: Vec<rusqlite::types::Value> = statement.params.iter().map(to_sql).collect();
            transaction
                .execute(statement.sql, rusqlite::params_from_iter(params))
                .map_err(rejected)?;
        }
        transaction.commit().map_err(rejected)
    }

    async fn query_json(&self, query: &SqlStatement) -> Result<String, DatabaseError> {
        let connection = self.connection.borrow();
        let mut prepared = connection.prepare(query.sql).map_err(rejected)?;
        let names: Vec<String> = prepared.column_names().map(str::to_owned).collect();
        let params: Vec<rusqlite::types::Value> = query.params.iter().map(to_sql).collect();
        let mut rows = prepared
            .query(rusqlite::params_from_iter(params))
            .map_err(rejected)?;
        let mut objects = Vec::new();
        while let Some(row) = rows.next().map_err(rejected)? {
            let mut object = Map::new();
            for (index, name) in names.iter().enumerate() {
                object.insert(name.clone(), to_json(row.get_ref(index).map_err(rejected)?));
            }
            objects.push(Value::Object(object));
        }
        Ok(Value::Array(objects).to_string())
    }
}
