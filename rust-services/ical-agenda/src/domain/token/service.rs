use crate::domain::token::model::{CalendarToken, CalendarTokenInfo, CreatedCalendarTokenInfo};
use crate::domain::token::repository::CalendarTokenRepository;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use hex::encode as hex;
use rand::rngs::OsRng;
use rand::{Rng, TryRng};
use sha2::{Digest, Sha256};
use std::sync::Arc;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

pub enum CalendarTokenError {
    TokenNotFound,
    TokenRevoked,
    TokenAlreadyRevoked,
    TokenExpired,
    TokenLifetimeInvalid(Duration),
    UserIdNotFound(i64),
    DatabaseError(String),
}

pub trait CalendarTokenService {
    fn generate_token(
        &self,
        user_id: i64,
        token_lifetime: Option<Duration>,
    ) -> Result<CreatedCalendarTokenInfo, CalendarTokenError>;
    fn get_user_id_from_token(&self, token: &String) -> Result<i64, CalendarTokenError>;
    fn revoke_token(&self, token_id: &Uuid) -> Result<(), CalendarTokenError>;
    fn get_tokens_by_user_id(&self, user_id: i64)
    -> Result<Vec<CalendarToken>, CalendarTokenError>;
}

pub struct CalendarTokenServiceImpl {
    os_rng: Arc<OsRng>,
    token_repository: CalendarTokenRepository,
}

impl CalendarTokenService for CalendarTokenServiceImpl {
    fn generate_token(
        &self,
        user_id: i64,
        token_lifetime: Option<Duration>,
    ) -> Result<String, CalendarTokenError> {
        if !self.validate_user_id(user_id) {
            Err(CalendarTokenError::UserIdNotFound)
        }
        if token_lifetime.is_some() {
            let token_lifetime = token_lifetime.unwrap();
            if token_lifetime.is_negative() {
                Err(CalendarTokenError::TokenLifetimeInvalid)
            }
            if token_lifetime.lt(Duration::new(60 * 60 * 1 /*1h*/, 0)) {
                Err(CalendarTokenError::TokenLifetimeInvalid)
            }
        }
        // Generate a random token
        let mut token = [0u8, 32];
        self.os_rng.fill_bytes(&mut token);

        // URL Safe Base64 encoding
        let token = URL_SAFE_NO_PAD.encode(token);

        // Hash it
        let hash = self.hash_token(token);

        // Calculate token expiry
        let token_expiry = match token_lifetime {
            None => None,
            Some(lifetime) => OffsetDateTime::now_utc().checked_add(lifetime),
        };
        let calendar_token = CalendarToken {
            created_at: OffsetDateTime::now_utc(),
            revoked_at: None,
            expires_at: token_expiry,
            user_id: user_id,
            token_hash: hash,
            id: Uuid::now_v7(),
        };

        // Save the token in the db
        self.token_repository.save_token(calendarToken);

        // Return the generated token
        Ok(CreatedCalendarTokenInfo {
            token,
            ..calendar_token
        })
    }

    fn get_user_id_from_token(&self, token: &String) -> Option<i64> {
        let hash = hash_token(token);

        let calendar_token = self.token_repository.get_token_by_hash(hash);
        match calendar_token {
            None => Err(CalendarTokenError::TokenNotFoundOrRevoked),
            Some(calendar_token) => {
                let now = OffsetDateTime::now_utc();
                if (calendar_token
                    .expires_at
                    .is_some_and(|expiry| expiry.le(now)))
                {
                    Err(CalendarTokenError::TokenExpired)
                }
                if (calendar_token.revoked_at.is_some()) {
                    Err(CalendarTokenError::TokenRevoked)
                }
            }
        }
    }

    fn revoke_token(&self, token_id: &Uuid) -> Result<(), CalendarTokenError> {
        let calendar_token = self.token_repository.get_token_by_id(token_id);
        if calendar_token.is_none() {
            Err(CalendarTokenError::TokenNotFound)
        }
        let calendar_token = calendar_token.unwrap();
        if calendar_token.revoked_at.is_some() {
            Err(CalendarTokenError::TokenAlreadyRevoked)
        }
        if calendar_token
            .expires_at
            .is_some_and(|expiry| expiry.le(OffsetDateTime::now_utc()))
        {
            Err(CalendarTokenError::TokenExpired)
        }
        let calendar_token = CalendarToken {
            revoked_at: OffsetDateTime::now_utc(),
            ..calendar_token
        };
        self.token_repository.update_token(calendar_token);
    }

    fn get_tokens_by_user_id(
        &self,
        user_id: i64,
    ) -> Result<Vec<CalendarToken>, CalendarTokenError> {
        if !self.validate_user_id(user_id) {
            Err(CalendarTokenError::UserIdNotFound)
        }
        let user_tokens = self.token_repository.get_tokens_by_user_id(user_id);
        if user_tokens.is_none() {
            Err(CalendarTokenError::DatabaseError)
        }
        let user_tokens = user_tokens.unwrap();
        let now = OffsetDateTime::now_utc();
        user_tokens
            .filter(|token| token.expires_at.lt(now) || token.revoked_at.is_some())
            .map(|token| CalendarTokenInfo { ..token })
    }

    fn hash_token(&self, token: &String) -> String {
        hex(Sha256::digest(token.as_bytes()))
    }

    fn validate_user_id(&self, user_id: i64) -> bool {
        true // TODO User id validation
    }
}
