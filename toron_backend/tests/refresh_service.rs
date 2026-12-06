//! Refresh token rules that depend on time, on the in-memory store with fixed clocks.

mod support;

use std::sync::Arc;

use chrono::TimeDelta;
use support::fixtures::{NOW, at};
use toron_backend::{
    auth::{PasswordHasher, RefreshToken, TokenIssuer, TokenKey},
    config::{AccessTokenTtl, TokenAudience},
    domain::{EmailAddress, Password, Timestamp},
    repositories::memory::MemoryStore,
    services::{AuthService, FixedClock, REFRESH_REUSE_GRACE, REFRESH_TOKEN_TTL, ServiceError},
};

struct Fixture {
    store: Arc<MemoryStore>,
    key: Arc<TokenKey>,
    hasher: Arc<PasswordHasher>,
}

impl Fixture {
    fn new() -> Self {
        Self {
            store: Arc::new(MemoryStore::default()),
            key: Arc::new(TokenKey::generate().expect("key")),
            hasher: Arc::new(PasswordHasher::fast_for_tests().expect("hasher")),
        }
    }

    /// The auth service as it runs `after` the sign-in instant [`NOW`].
    fn at(&self, after: TimeDelta) -> AuthService {
        let now = Timestamp::from_datetime(at(NOW).as_datetime() + after);
        AuthService::new(
            self.store.clone(),
            self.store.clone(),
            self.hasher.clone(),
            TokenIssuer::new(
                self.key.clone(),
                TokenAudience::default(),
                AccessTokenTtl::DEFAULT,
            ),
            Arc::new(FixedClock(now)),
        )
    }

    /// Signs up and in at [`NOW`] and returns the first refresh token.
    async fn signed_in(&self) -> RefreshToken {
        let service = self.at(TimeDelta::zero());
        let email = EmailAddress::parse("ada@example.org").expect("email");
        let password = Password::parse_new("correct horse battery").expect("password");
        service
            .register(email.clone(), password.clone())
            .await
            .expect("registered");
        service
            .login(email, password)
            .await
            .expect("signed in")
            .refresh
            .expect("a refresh token")
    }
}

fn rotated(grant: Result<toron_backend::services::Grant, ServiceError>) -> RefreshToken {
    grant.expect("refreshed").refresh.expect("a successor")
}

fn is_invalid_session<T: std::fmt::Debug>(outcome: Result<T, ServiceError>) -> bool {
    matches!(outcome, Err(ServiceError::InvalidSession))
}

#[tokio::test]
async fn a_user_back_after_weeks_offline_stays_signed_in() {
    let fixture = Fixture::new();
    let first = fixture.signed_in().await;

    let later = fixture.at(REFRESH_TOKEN_TTL - TimeDelta::days(1));
    let grant = later.refresh(&first).await.expect("still valid");

    let user = later
        .authenticate(grant.access.expose())
        .expect("a valid access token");
    assert_eq!(user, grant.access.user_id);
    assert!(grant.refresh.is_some(), "the session slides forward");
}

#[tokio::test]
async fn an_unused_token_expires() {
    let fixture = Fixture::new();
    let first = fixture.signed_in().await;

    let expired = fixture.at(REFRESH_TOKEN_TTL).refresh(&first).await;

    assert!(is_invalid_session(expired));
}

#[tokio::test]
async fn reuse_inside_the_grace_window_gets_only_an_access_token() {
    let fixture = Fixture::new();
    let first = fixture.signed_in().await;
    let successor = rotated(fixture.at(TimeDelta::minutes(1)).refresh(&first).await);

    let again = fixture
        .at(TimeDelta::minutes(1) + REFRESH_REUSE_GRACE)
        .refresh(&first)
        .await
        .expect("inside the grace window");

    assert!(again.refresh.is_none());
    let next = fixture.at(TimeDelta::minutes(2)).refresh(&successor).await;
    assert!(next.is_ok(), "the successor still works");
}

#[tokio::test]
async fn reuse_after_the_grace_window_revokes_the_whole_family() {
    let fixture = Fixture::new();
    let first = fixture.signed_in().await;
    let successor = rotated(fixture.at(TimeDelta::minutes(1)).refresh(&first).await);

    let replay_time = TimeDelta::minutes(1) + REFRESH_REUSE_GRACE + TimeDelta::seconds(1);
    let replay = fixture.at(replay_time).refresh(&first).await;

    assert!(is_invalid_session(replay), "a replayed token is refused");
    let legit = fixture.at(replay_time).refresh(&successor).await;
    assert!(is_invalid_session(legit), "the thief's chain is cut too");
}

#[tokio::test]
async fn sign_out_revokes_every_token_of_the_sign_in() {
    let fixture = Fixture::new();
    let first = fixture.signed_in().await;
    let service = fixture.at(TimeDelta::minutes(1));
    let successor = rotated(service.refresh(&first).await);

    service.logout(&successor).await.expect("signed out");

    assert!(is_invalid_session(service.refresh(&successor).await));
    let unknown = RefreshToken::generate().expect("token");
    service
        .logout(&unknown)
        .await
        .expect("unknown tokens are ignored");
}

#[tokio::test]
async fn two_sign_ins_are_independent() {
    let fixture = Fixture::new();
    let phone = fixture.signed_in().await;
    let service = fixture.at(TimeDelta::zero());
    let laptop = service
        .login(
            EmailAddress::parse("ada@example.org").expect("email"),
            Password::parse_existing("correct horse battery").expect("password"),
        )
        .await
        .expect("signed in")
        .refresh
        .expect("refresh token");

    service.logout(&phone).await.expect("signed out");

    assert!(service.refresh(&laptop).await.is_ok());
}
