use super::{RefreshError, Refreshed};
use crate::models::{AccessToken, Session};

/// What to do with the stored session once the startup refresh has answered.
#[derive(Clone, Debug, PartialEq)]
pub enum RestoreAction {
    /// The session is valid: use this access token.
    UseToken(AccessToken),
    /// The backend ended the session, or it belongs to someone else: sign out on this device.
    SignOut,
    /// The backend could not be reached: stay signed in with local data and retry later.
    StayOffline,
}

/// Decides what the refresh `outcome` means for the stored `session`.
pub fn restore_action(
    session: &Session,
    outcome: Result<Refreshed, RefreshError>,
) -> RestoreAction {
    match outcome {
        Ok(refreshed) if refreshed.user_id == session.user_id => {
            RestoreAction::UseToken(refreshed.access_token)
        }
        Ok(_) | Err(RefreshError::Expired) => RestoreAction::SignOut,
        Err(RefreshError::Unavailable) => RestoreAction::StayOffline,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{EmailAddress, UserId};

    const ADA: &str = "11111111-1111-4111-8111-111111111111";

    fn session() -> Session {
        Session {
            user_id: UserId::parse(ADA).expect("id"),
            email: EmailAddress::parse("ada@example.org").expect("email"),
        }
    }

    fn refreshed(user: &str) -> Refreshed {
        Refreshed {
            user_id: UserId::parse(user).expect("id"),
            access_token: AccessToken::new("token".to_owned()),
        }
    }

    #[test]
    fn a_valid_refresh_gives_the_token() {
        assert_eq!(
            restore_action(&session(), Ok(refreshed(ADA))),
            RestoreAction::UseToken(AccessToken::new("token".to_owned()))
        );
    }

    #[test]
    fn being_offline_keeps_the_session() {
        assert_eq!(
            restore_action(&session(), Err(RefreshError::Unavailable)),
            RestoreAction::StayOffline
        );
    }

    #[test]
    fn a_refused_or_foreign_session_signs_out() {
        assert_eq!(
            restore_action(&session(), Err(RefreshError::Expired)),
            RestoreAction::SignOut
        );
        let other = refreshed("22222222-2222-4222-8222-222222222222");
        assert_eq!(
            restore_action(&session(), Ok(other)),
            RestoreAction::SignOut
        );
    }
}
