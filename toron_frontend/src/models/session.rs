use super::{EmailAddress, UserId};
use serde::{Deserialize, Serialize};

/// Who is signed in on this device. It holds no secret, so it can be kept in local storage
/// and survive reloads, even offline.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Session {
    pub user_id: UserId,
    pub email: EmailAddress,
}
