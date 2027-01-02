use super::schema::{CONTRIBUTIONS_TABLE, DAILY_PLANS_TABLE, REMINDERS_TABLE, TASKS_TABLE};
use serde::Deserialize;
use serde_json::{Map, Value};
use std::fmt;

/// The kind of change PowerSync recorded for a row.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "UPPERCASE")]
pub enum CrudOperation {
    Put,
    Patch,
    Delete,
}

/// One local change waiting in the upload queue, as sent by the database bridge: the id of the
/// row, the table it belongs to, and the columns that were written.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct CrudEntry {
    pub id: String,
    pub op: CrudOperation,
    pub table: String,
    pub data: Option<Map<String, Value>>,
}

/// An HTTP method of the write API.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UploadMethod {
    Put,
    Patch,
    Delete,
}

/// A request of the backend write API: what to send to apply one [`CrudEntry`].
#[derive(Clone, Debug, PartialEq)]
pub struct UploadRequest {
    pub method: UploadMethod,
    pub path: String,
    pub body: Option<Value>,
}

/// Why a change cannot be turned into a request of the write API (it is not retried).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UploadMappingError {
    UnknownTable(String),
    InvalidId,
    NothingToSend,
}

impl fmt::Display for UploadMappingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownTable(_) => formatter.write_str("the change is for an unknown table"),
            Self::InvalidId => formatter.write_str("the change has an invalid id"),
            Self::NothingToSend => formatter.write_str("the change has nothing to send"),
        }
    }
}

/// What the write API accepts for the rows of a table.
struct WritableTable {
    name: &'static str,
    /// Path segment of the collection in the write API.
    collection: &'static str,
    put_fields: &'static [&'static str],
    patch_fields: &'static [&'static str],
    /// The fields of a `PATCH` that `null` empties; `null` is never sent for the others.
    clearable_fields: &'static [&'static str],
}

const WRITABLE_TABLES: [WritableTable; 4] = [
    WritableTable {
        name: TASKS_TABLE,
        collection: "tasks",
        put_fields: &[
            "owner_id",
            "title",
            "description",
            "status",
            "schedule",
            "priority",
            "abandoned_at",
            "carried_from",
            "triaged_at",
            "to_deepen_since",
            "created_at",
            "updated_at",
        ],
        patch_fields: &[
            "title",
            "description",
            "status",
            "schedule",
            "priority",
            "abandoned_at",
            "carried_from",
            "triaged_at",
            "to_deepen_since",
            "updated_at",
        ],
        clearable_fields: &["abandoned_at", "carried_from", "to_deepen_since"],
    },
    WritableTable {
        name: CONTRIBUTIONS_TABLE,
        collection: "contributions",
        put_fields: &["task_id", "owner_id", "content", "created_at", "updated_at"],
        patch_fields: &["content", "updated_at"],
        clearable_fields: &[],
    },
    WritableTable {
        name: DAILY_PLANS_TABLE,
        collection: "daily-plans",
        put_fields: &[
            "owner_id",
            "day",
            "top_task_id",
            "completed_at",
            "created_at",
            "updated_at",
        ],
        patch_fields: &["top_task_id", "completed_at", "updated_at"],
        clearable_fields: &["top_task_id"],
    },
    WritableTable {
        name: REMINDERS_TABLE,
        collection: "reminders",
        put_fields: &["owner_id", "task_id", "due_at", "shown_at"],
        patch_fields: &[],
        clearable_fields: &[],
    },
];

/// Turns one local change into the requests that apply it, in order.
///
/// A soft delete (`deleted_at` written) becomes a `DELETE`, since the write API takes deletions
/// as such; other columns are passed on when the API accepts them.
///
/// Returns an [`UploadMappingError`] when the change cannot be expressed with the write API.
pub fn upload_requests(entry: &CrudEntry) -> Result<Vec<UploadRequest>, UploadMappingError> {
    let table = WRITABLE_TABLES
        .iter()
        .find(|table| table.name == entry.table)
        .ok_or_else(|| UploadMappingError::UnknownTable(entry.table.clone()))?;
    if entry.id.is_empty() || !entry.id.chars().all(|c| c.is_ascii_hexdigit() || c == '-') {
        return Err(UploadMappingError::InvalidId);
    }
    let path = format!("/api/{}/{}", table.collection, entry.id);
    let request = |method, body| UploadRequest {
        method,
        path: path.clone(),
        body,
    };
    let deleted = entry
        .data
        .as_ref()
        .is_some_and(|data| data.get("deleted_at").is_some_and(|value| !value.is_null()));
    let pick = |fields: &[&str], clearable: &[&str]| -> Map<String, Value> {
        entry
            .data
            .iter()
            .flatten()
            .filter(|(name, value)| {
                let name = name.as_str();
                fields.contains(&name) && (!value.is_null() || clearable.contains(&name))
            })
            .map(|(name, value)| (name.clone(), value.clone()))
            .collect()
    };

    match entry.op {
        CrudOperation::Delete => Ok(vec![request(UploadMethod::Delete, None)]),
        CrudOperation::Put => {
            let mut requests = vec![request(
                UploadMethod::Put,
                Some(Value::Object(pick(table.put_fields, &[]))),
            )];
            if deleted {
                requests.push(request(UploadMethod::Delete, None));
            }
            Ok(requests)
        }
        CrudOperation::Patch if deleted => Ok(vec![request(UploadMethod::Delete, None)]),
        CrudOperation::Patch => {
            let body = pick(table.patch_fields, table.clearable_fields);
            if body.is_empty() {
                Err(UploadMappingError::NothingToSend)
            } else {
                Ok(vec![request(
                    UploadMethod::Patch,
                    Some(Value::Object(body)),
                )])
            }
        }
    }
}

/// Parses the JSON array of changes sent by the database bridge.
///
/// Returns `None` when it is not an array of changes.
pub fn parse_crud_entries(json: &str) -> Option<Vec<CrudEntry>> {
    serde_json::from_str(json).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const ID: &str = "11111111-1111-4111-8111-111111111111";

    fn entry(op: &str, table: &str, data: Value) -> CrudEntry {
        parse_crud_entries(&json!([{"id": ID, "op": op, "table": table, "data": data}]).to_string())
            .expect("entry")
            .remove(0)
    }

    #[test]
    fn a_new_task_is_put_with_the_columns_the_api_accepts() {
        let requests = upload_requests(&entry(
            "PUT",
            "tasks",
            json!({"owner_id": "o", "title": "T", "description": "", "status": "todo",
                   "schedule": "deadline:2027-01-08", "priority": "p1",
                   "created_at": "c", "updated_at": "u", "deleted_at": null}),
        ))
        .expect("requests");
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].method, UploadMethod::Put);
        assert_eq!(requests[0].path, format!("/api/tasks/{ID}"));
        let body = requests[0].body.as_ref().expect("body");
        assert_eq!(body["title"], "T");
        assert_eq!(body["description"], "");
        assert_eq!(body["schedule"], "deadline:2027-01-08");
        assert_eq!(body["priority"], "p1");
        assert!(body.get("deleted_at").is_none());
    }

    #[test]
    fn an_edit_is_a_patch_of_the_changed_columns_only() {
        let requests = upload_requests(&entry(
            "PATCH",
            "tasks",
            json!({"status": "done", "schedule": "whenever", "priority": "p3", "updated_at": "u",
                   "unknown": 1}),
        ))
        .expect("requests");
        assert_eq!(requests[0].method, UploadMethod::Patch);
        assert_eq!(
            requests[0].body,
            Some(
                json!({"status": "done", "schedule": "whenever", "priority": "p3", "updated_at": "u"})
            )
        );
    }

    #[test]
    fn emptying_a_field_sends_null_but_a_new_task_does_not() {
        let data = json!({"abandoned_at": null, "to_deepen_since": null, "schedule": null, "triaged_at": null, "updated_at": "u"});
        let patch = upload_requests(&entry("PATCH", "tasks", data.clone())).expect("requests");
        assert_eq!(
            patch[0].body,
            Some(json!({"abandoned_at": null, "to_deepen_since": null, "updated_at": "u"}))
        );
        let put = upload_requests(&entry("PUT", "tasks", data)).expect("requests");
        assert_eq!(put[0].body, Some(json!({"updated_at": "u"})));
    }

    #[test]
    fn a_shown_reminder_is_put_without_its_empty_task() {
        let data = json!({"owner_id": "o", "task_id": null, "due_at": "2027-01-04T18:00",
                          "shown_at": "s"});
        let requests = upload_requests(&entry("PUT", "reminders", data)).expect("requests");
        assert_eq!(requests[0].path, format!("/api/reminders/{ID}"));
        assert_eq!(
            requests[0].body,
            Some(json!({"owner_id": "o", "due_at": "2027-01-04T18:00", "shown_at": "s"}))
        );
    }

    #[test]
    fn a_daily_plan_has_its_own_collection() {
        let data = json!({"owner_id": "o", "day": "2027-01-03", "top_task_id": null,
                          "created_at": "c", "updated_at": "u"});
        let requests = upload_requests(&entry("PUT", "daily_plans", data)).expect("requests");
        assert_eq!(requests[0].path, format!("/api/daily-plans/{ID}"));
        assert_eq!(
            requests[0].body,
            Some(
                json!({"owner_id": "o", "day": "2027-01-03", "created_at": "c",
                        "updated_at": "u"})
            )
        );
    }

    #[test]
    fn a_soft_delete_is_a_delete_request() {
        for table in ["tasks", "contributions"] {
            let requests = upload_requests(&entry(
                "PATCH",
                table,
                json!({"deleted_at": "2026-01-31T09:30:00.000Z", "updated_at": "u"}),
            ))
            .expect("requests");
            assert_eq!(requests.len(), 1);
            assert_eq!(requests[0].method, UploadMethod::Delete);
            assert_eq!(requests[0].path, format!("/api/{table}/{ID}"));
            assert_eq!(requests[0].body, None);
        }
    }

    #[test]
    fn a_row_created_already_deleted_is_put_then_deleted() {
        let requests = upload_requests(&entry(
            "PUT",
            "contributions",
            json!({"task_id": "t", "owner_id": "o", "content": "c", "created_at": "c",
                   "updated_at": "u", "deleted_at": "d"}),
        ))
        .expect("requests");
        assert_eq!(
            requests
                .iter()
                .map(|request| request.method)
                .collect::<Vec<_>>(),
            vec![UploadMethod::Put, UploadMethod::Delete]
        );
    }

    #[test]
    fn refuses_what_the_api_cannot_express() {
        assert_eq!(
            upload_requests(&entry("PATCH", "tasks", json!({"unknown": 1}))),
            Err(UploadMappingError::NothingToSend)
        );
        assert!(matches!(
            upload_requests(&entry("PUT", "users", json!({}))),
            Err(UploadMappingError::UnknownTable(_))
        ));
        let mut hostile = entry("DELETE", "tasks", json!(null));
        hostile.id = "../admin".to_owned();
        assert_eq!(
            upload_requests(&hostile),
            Err(UploadMappingError::InvalidId)
        );
    }

    #[test]
    fn rejects_malformed_bridge_json() {
        assert_eq!(parse_crud_entries("{}"), None);
        assert_eq!(parse_crud_entries(r#"[{"id":1}]"#), None);
    }
}
