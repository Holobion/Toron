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

const TASK_PUT_FIELDS: [&str; 8] = [
    "owner_id",
    "title",
    "description",
    "status",
    "schedule",
    "priority",
    "created_at",
    "updated_at",
];
const TASK_PATCH_FIELDS: [&str; 6] = [
    "title",
    "description",
    "status",
    "schedule",
    "priority",
    "updated_at",
];
const CONTRIBUTION_PUT_FIELDS: [&str; 5] =
    ["task_id", "owner_id", "content", "created_at", "updated_at"];
const CONTRIBUTION_PATCH_FIELDS: [&str; 2] = ["content", "updated_at"];

/// Turns one local change into the requests that apply it, in order.
///
/// A soft delete (`deleted_at` written) becomes a `DELETE`, since the write API takes deletions
/// as such; other columns are passed on when the API accepts them.
///
/// Returns an [`UploadMappingError`] when the change cannot be expressed with the write API.
pub fn upload_requests(entry: &CrudEntry) -> Result<Vec<UploadRequest>, UploadMappingError> {
    let (collection, put_fields, patch_fields): (&str, &[&str], &[&str]) =
        match entry.table.as_str() {
            "tasks" => ("tasks", &TASK_PUT_FIELDS, &TASK_PATCH_FIELDS),
            "contributions" => (
                "contributions",
                &CONTRIBUTION_PUT_FIELDS,
                &CONTRIBUTION_PATCH_FIELDS,
            ),
            other => return Err(UploadMappingError::UnknownTable(other.to_owned())),
        };
    if entry.id.is_empty() || !entry.id.chars().all(|c| c.is_ascii_hexdigit() || c == '-') {
        return Err(UploadMappingError::InvalidId);
    }
    let path = format!("/api/{collection}/{}", entry.id);
    let request = |method, body| UploadRequest {
        method,
        path: path.clone(),
        body,
    };
    let deleted = entry
        .data
        .as_ref()
        .is_some_and(|data| data.get("deleted_at").is_some_and(|value| !value.is_null()));
    let pick = |fields: &[&str]| -> Map<String, Value> {
        entry
            .data
            .iter()
            .flatten()
            .filter(|(name, value)| fields.contains(&name.as_str()) && !value.is_null())
            .map(|(name, value)| (name.clone(), value.clone()))
            .collect()
    };

    match entry.op {
        CrudOperation::Delete => Ok(vec![request(UploadMethod::Delete, None)]),
        CrudOperation::Put => {
            let mut requests = vec![request(
                UploadMethod::Put,
                Some(Value::Object(pick(put_fields))),
            )];
            if deleted {
                requests.push(request(UploadMethod::Delete, None));
            }
            Ok(requests)
        }
        CrudOperation::Patch if deleted => Ok(vec![request(UploadMethod::Delete, None)]),
        CrudOperation::Patch => {
            let body = pick(patch_fields);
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
