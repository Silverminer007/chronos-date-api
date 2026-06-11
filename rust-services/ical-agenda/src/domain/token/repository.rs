use uuid::Uuid;
use crate::domain::token::model::CalendarToken;

pub trait CalendarTokenRepository {
    fn save_token(&self, token: &CalendarToken);
    fn get_token_by_id(&self, token_id: &Uuid) -> Option<CalendarToken>;
    fn get_token_by_hash(&self, token_hash: &String) -> Option<CalendarToken>;
    fn get_tokens_by_user_id(&self, user_id: i64) -> Option<Vec<CalendarToken>>;
    fn update_token(&self, token: &CalendarToken);
}
