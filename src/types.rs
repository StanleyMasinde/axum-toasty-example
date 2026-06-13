use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(Clone)]
pub struct AppState {
    pub db_connection: toasty::Db,
}

#[derive(Serialize)]
pub struct UserResponse {
    pub id: u64,
    pub name: String,
    pub username: String,
    pub email: String,
    pub tweets: Option<Vec<TweetResponse>>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Deserialize, Validate)]
pub struct CreateTweetRequest {
    pub in_reply_to: Option<u64>,
    #[validate(required)]
    pub body: Option<String>,
}

#[derive(Serialize)]
pub struct ValidationErrorResponse {
    pub errors: Vec<String>,
}

#[derive(Serialize)]
pub struct TweetResponse {
    pub id: u64,
    pub user_id: u64,
    pub in_repy_to: Option<u64>,
    pub body: String,
    pub user: Option<UserResponse>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Serialize)]
pub struct NotFoundError {
    pub message: String,
}
