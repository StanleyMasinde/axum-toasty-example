use axum::{
    Json, debug_handler,
    extract::{self, Path, State},
    http::StatusCode,
    response::IntoResponse,
};
use validator::Validate;

use crate::{
    models::Tweet,
    types::{AppState, CreateTweetRequest, NotFoundError, TweetResponse, ValidationErrorResponse},
};

pub async fn all_tweets(State(state): State<AppState>) -> impl IntoResponse {
    let mut db = state.db_connection;
    let tweets = Tweet::all()
        .exec(&mut db)
        .await
        .expect("Failed to get tweets.");

    let res: Vec<TweetResponse> = tweets
        .iter()
        .map(|tweet| TweetResponse {
            id: tweet.id,
            user_id: tweet.user_id,
            in_repy_to: tweet.in_repy_to,
            body: tweet.body.clone(),
            user: None,
            created_at: tweet.created_at.to_string(),
            updated_at: tweet.created_at.to_string(),
        })
        .collect();

    Json(res)
}

pub async fn create_tweet(
    State(state): State<AppState>,
    extract::Json(payload): extract::Json<CreateTweetRequest>,
) -> impl IntoResponse {
    let mut db = state.db_connection;

    if let Err(validation_errors) = payload.validate() {
        let errors: Vec<String> = validation_errors
            .field_errors()
            .values()
            .flat_map(|errs| errs.iter().map(|e| e.message.as_ref().unwrap().to_string()))
            .collect();

        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(ValidationErrorResponse { errors }).into_response(),
        );
    }

    let new_tweet = toasty::create!(Tweet {
        user_id: 1,
        in_repy_to: payload.in_reply_to,
        body: payload.body.unwrap()
    })
    .exec(&mut db)
    .await
    .unwrap();

    (
        StatusCode::CREATED,
        Json(TweetResponse {
            id: new_tweet.id,
            user_id: new_tweet.user_id,
            in_repy_to: new_tweet.in_repy_to,
            body: new_tweet.body,
            user: None,
            created_at: new_tweet.created_at.to_string(),
            updated_at: new_tweet.updated_at.to_string(),
        })
        .into_response(),
    )
}

pub async fn get_tweet_by_id(
    State(state): State<AppState>,
    extract::Path(tweet_id): Path<u64>,
) -> impl IntoResponse {
    let mut db = state.db_connection;
    if let Ok(tweet) = Tweet::get_by_id(&mut db, tweet_id).await {
        return (
            StatusCode::OK,
            Json(TweetResponse {
                id: tweet.id,
                user_id: tweet.user_id,
                in_repy_to: tweet.in_repy_to,
                body: tweet.body,
                user: None,
                created_at: tweet.created_at.to_string(),
                updated_at: tweet.created_at.to_string(),
            })
            .into_response(),
        );
    }

    (
        StatusCode::NOT_FOUND,
        Json(NotFoundError {
            message: "Tweet not found.".to_string(),
        })
        .into_response(),
    )
}

#[debug_handler]
pub async fn update_tweet(
    State(state): State<AppState>,
    Path(tweet_id): Path<u64>,
    extract::Json(payload): extract::Json<CreateTweetRequest>,
) -> impl IntoResponse {
    let mut db = state.db_connection;
    if let Ok(mut tweet) = Tweet::get_by_id(&mut db, tweet_id).await {
        toasty::update!(tweet {
            body: payload.body.unwrap(),
            updated_at: jiff::Timestamp::now()
        })
        .exec(&mut db)
        .await
        .unwrap();

        return (
            StatusCode::OK,
            Json(TweetResponse {
                id: tweet.id,
                user_id: tweet.user_id,
                in_repy_to: tweet.in_repy_to,
                body: tweet.body,
                user: None,
                created_at: tweet.created_at.to_string(),
                updated_at: tweet.created_at.to_string(),
            })
            .into_response(),
        );
    }

    (
        StatusCode::NOT_FOUND,
        Json(NotFoundError {
            message: "Tweet not found.".to_string(),
        })
        .into_response(),
    )
}

pub async fn delete_tweet(
    State(state): State<AppState>,
    Path(tweet_id): Path<u64>,
) -> impl IntoResponse {
    let mut db = state.db_connection;
    Tweet::delete_by_id(&mut db, tweet_id).await.unwrap();
    StatusCode::NO_CONTENT.into_response()
}
