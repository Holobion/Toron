use serde::Serialize;
use std::fmt;

/// A value bound to a SQL parameter.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum SqlValue {
    Text(String),
    Integer(i64),
    Null,
}

impl From<&str> for SqlValue {
    fn from(text: &str) -> Self {
        Self::Text(text.to_owned())
    }
}

impl From<String> for SqlValue {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

impl From<i64> for SqlValue {
    fn from(number: i64) -> Self {
        Self::Integer(number)
    }
}

impl<T: Into<SqlValue>> From<Option<T>> for SqlValue {
    fn from(value: Option<T>) -> Self {
        value.map_or(Self::Null, Into::into)
    }
}

/// One SQL statement with its parameters, bound by position (`?`).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SqlStatement {
    pub sql: &'static str,
    pub params: Vec<SqlValue>,
}

impl SqlStatement {
    /// Builds a statement from its SQL text and its parameters.
    pub fn new(sql: &'static str, params: Vec<SqlValue>) -> Self {
        Self { sql, params }
    }

    /// Returns the parameters as a JSON array, the shape the database bridge expects.
    pub fn params_json(&self) -> String {
        serde_json::to_string(&self.params).unwrap_or_else(|_| "[]".to_owned())
    }
}

/// Why a local database operation failed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DatabaseError {
    /// The database could not be opened or used.
    Unavailable,
    /// A statement was refused; `reason` is the database's message (never contains user data).
    Rejected { reason: String },
    /// A query returned rows that do not have the expected shape.
    InvalidRows,
}

impl fmt::Display for DatabaseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable => formatter.write_str("the local database is unavailable"),
            Self::Rejected { reason } => write!(formatter, "the local database refused: {reason}"),
            Self::InvalidRows => formatter.write_str("the local database returned invalid rows"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_parameters_as_a_plain_json_array() {
        let statement = SqlStatement::new(
            "SELECT ?, ?, ?",
            vec!["a".into(), 3.into(), Option::<String>::None.into()],
        );
        assert_eq!(statement.params_json(), r#"["a",3,null]"#);
    }
}
