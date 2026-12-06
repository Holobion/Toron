use serde::Deserialize;

/// What the PowerSync client reports about its connection, as sent by the database bridge.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
pub struct ConnectionStatus {
    pub connected: bool,
    pub connecting: bool,
    pub uploading: bool,
    pub downloading: bool,
    pub has_synced: bool,
    pub upload_error: Option<String>,
    pub download_error: Option<String>,
}

/// How many local changes still wait to be uploaded, and how many were refused for good.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq)]
pub struct QueueStatus {
    pub pending: u32,
    pub failed: u32,
}

/// The query behind [`QueueStatus`]: the upload queue and the recorded failures.
pub const QUEUE_STATUS_QUERY: &str = "SELECT (SELECT count(*) FROM ps_crud) AS pending, \
     (SELECT count(*) FROM upload_failures) AS failed";

#[allow(
    dead_code,
    reason = "shown by the synchronization status interface (story 4.7)"
)]
/// What the user is told about the synchronization as a whole.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SyncSummary {
    /// The app is not connected to the sync service (offline, or the service is down).
    Offline,
    /// A connection to the sync service is being established.
    Connecting,
    /// Connected, and exchanging data now or with changes still waiting to be uploaded.
    Syncing,
    /// Connected, everything uploaded and downloaded.
    UpToDate,
}

/// The combined synchronization state shown in the interface.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SyncState {
    pub connection: ConnectionStatus,
    pub queue: QueueStatus,
}

#[allow(
    dead_code,
    reason = "shown by the synchronization status interface (story 4.7)"
)]
impl SyncState {
    /// Summarizes the state for the global indicator: offline wins over everything, then
    /// connecting, then syncing (transfers running or changes waiting), else up to date.
    pub fn summary(&self) -> SyncSummary {
        let connection = &self.connection;
        if connection.connected {
            let busy = connection.uploading || connection.downloading || self.queue.pending > 0;
            if busy || !connection.has_synced {
                SyncSummary::Syncing
            } else {
                SyncSummary::UpToDate
            }
        } else if connection.connecting {
            SyncSummary::Connecting
        } else {
            SyncSummary::Offline
        }
    }

    /// Returns how many local changes are not on the server yet (waiting or refused).
    pub fn unsynced_changes(&self) -> u32 {
        self.queue.pending + self.queue.failed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(
        connected: bool,
        connecting: bool,
        busy: bool,
        has_synced: bool,
        pending: u32,
    ) -> SyncState {
        SyncState {
            connection: ConnectionStatus {
                connected,
                connecting,
                uploading: busy,
                has_synced,
                ..ConnectionStatus::default()
            },
            queue: QueueStatus { pending, failed: 0 },
        }
    }

    #[test]
    fn summarizes_the_connection() {
        assert_eq!(
            state(false, false, false, true, 0).summary(),
            SyncSummary::Offline
        );
        assert_eq!(
            state(false, true, false, false, 0).summary(),
            SyncSummary::Connecting
        );
        assert_eq!(
            state(true, false, true, true, 0).summary(),
            SyncSummary::Syncing
        );
        assert_eq!(
            state(true, false, false, true, 2).summary(),
            SyncSummary::Syncing
        );
        assert_eq!(
            state(true, false, false, false, 0).summary(),
            SyncSummary::Syncing
        );
        assert_eq!(
            state(true, false, false, true, 0).summary(),
            SyncSummary::UpToDate
        );
    }

    #[test]
    fn offline_with_changes_waiting_stays_offline() {
        let offline = state(false, false, false, true, 3);
        assert_eq!(offline.summary(), SyncSummary::Offline);
        assert_eq!(offline.unsynced_changes(), 3);
    }

    #[test]
    fn parses_the_bridge_json() {
        let parsed: ConnectionStatus = serde_json::from_str(
            r#"{"connected":true,"connecting":false,"uploading":false,"downloading":true,
                "has_synced":true,"upload_error":null,"download_error":"x"}"#,
        )
        .expect("status");
        assert!(parsed.connected && parsed.downloading);
        assert_eq!(parsed.download_error.as_deref(), Some("x"));
        let queue: QueueStatus =
            serde_json::from_str(r#"{"pending":2,"failed":1}"#).expect("queue");
        assert_eq!(
            queue,
            QueueStatus {
                pending: 2,
                failed: 1
            }
        );
    }
}
