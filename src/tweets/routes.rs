use axum::{
    Router,
    routing::get,
};

use crate::{
    tweets::handlers::{all_tweets, create_tweet, delete_tweet, get_tweet_by_id, update_tweet},
    types::AppState,
};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/tweets", get(all_tweets).post(create_tweet))
        .route(
            "/tweets/{id}",
            get(get_tweet_by_id)
                .patch(update_tweet)
                .delete(delete_tweet),
        )
}
