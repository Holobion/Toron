use serde::Serialize;

/// SQLite type of a column of the local database.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ColumnType {
    Text,
    Integer,
}

/// A column of a local table (PowerSync adds the `id` text primary key itself).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct ColumnSchema {
    pub name: &'static str,
    #[serde(rename = "type")]
    pub column_type: ColumnType,
}

/// A table of the local database. A local-only table is never uploaded nor downloaded.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct TableSchema {
    pub name: &'static str,
    pub local_only: bool,
    pub columns: &'static [ColumnSchema],
}

/// The schema of the local database, sent to PowerSync when the database is opened.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct LocalSchema {
    pub tables: &'static [TableSchema],
}

const fn text(name: &'static str) -> ColumnSchema {
    ColumnSchema {
        name,
        column_type: ColumnType::Text,
    }
}

const fn integer(name: &'static str) -> ColumnSchema {
    ColumnSchema {
        name,
        column_type: ColumnType::Integer,
    }
}

/// Name of the synchronized tasks table, as in PostgreSQL.
pub const TASKS_TABLE: &str = "tasks";
/// Name of the synchronized contributions table, as in PostgreSQL.
pub const CONTRIBUTIONS_TABLE: &str = "contributions";
/// Name of the synchronized daily plans table, as in PostgreSQL.
pub const DAILY_PLANS_TABLE: &str = "daily_plans";
pub const REMINDERS_TABLE: &str = "reminders";
/// Name of the local-only table recording changes the backend refused or could not take yet.
pub const UPLOAD_FAILURES_TABLE: &str = "upload_failures";

/// Toron's local schema: the synchronized tables mirror `doc/DATA_MODEL.md` (timestamps as
/// RFC 3339 text), plus the local-only `upload_failures` table, keyed by the failed row id.
pub const LOCAL_SCHEMA: LocalSchema = LocalSchema {
    tables: &[
        TableSchema {
            name: TASKS_TABLE,
            local_only: false,
            columns: &[
                text("owner_id"),
                text("title"),
                text("description"),
                text("status"),
                text("schedule"),
                text("priority"),
                text("abandoned_at"),
                text("carried_from"),
                text("triaged_at"),
                text("to_deepen_since"),
                text("created_at"),
                text("updated_at"),
                text("deleted_at"),
            ],
        },
        TableSchema {
            name: CONTRIBUTIONS_TABLE,
            local_only: false,
            columns: &[
                text("task_id"),
                text("owner_id"),
                text("content"),
                text("created_at"),
                text("updated_at"),
                text("deleted_at"),
            ],
        },
        TableSchema {
            name: DAILY_PLANS_TABLE,
            local_only: false,
            columns: &[
                text("owner_id"),
                text("day"),
                text("top_task_id"),
                text("completed_at"),
                text("created_at"),
                text("updated_at"),
            ],
        },
        TableSchema {
            name: REMINDERS_TABLE,
            local_only: false,
            columns: &[
                text("owner_id"),
                text("task_id"),
                text("due_at"),
                text("shown_at"),
            ],
        },
        TableSchema {
            name: UPLOAD_FAILURES_TABLE,
            local_only: true,
            columns: &[
                text("table_name"),
                text("kind"),
                integer("attempts"),
                text("failed_at"),
            ],
        },
    ],
};

impl LocalSchema {
    /// Returns the schema as JSON, the shape the database bridge expects.
    pub fn to_json(self) -> String {
        serde_json::to_string(&self).unwrap_or_else(|_| r#"{"tables":[]}"#.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn describes_every_table_for_the_bridge() {
        let json: serde_json::Value =
            serde_json::from_str(&LOCAL_SCHEMA.to_json()).expect("valid JSON");
        let tables = json["tables"].as_array().expect("tables");
        assert_eq!(tables.len(), 5);
        assert_eq!(tables[0]["name"], "tasks");
        assert_eq!(tables[0]["local_only"], false);
        assert_eq!(tables[0]["columns"][0]["name"], "owner_id");
        assert_eq!(tables[0]["columns"][0]["type"], "text");
        assert_eq!(tables[4]["local_only"], true);
        assert_eq!(tables[4]["columns"][2]["type"], "integer");
    }
}
