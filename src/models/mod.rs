#[derive(Debug, toasty::Model)]
pub struct User {
    #[key]
    #[auto]
    pub id: u64,

    pub name: String,

    #[unique]
    pub username: String,

    #[unique]
    pub email: String,

    #[has_many]
    pub tweets: toasty::Deferred<Vec<Tweet>>,

    #[auto]
    pub created_at: jiff::Timestamp,

    #[auto]
    pub updated_at: jiff::Timestamp,
}

#[derive(Debug, toasty::Model)]
pub struct Tweet {
    #[key]
    #[auto]
    pub id: u64,

    #[index]
    pub user_id: u64,

    pub in_repy_to: Option<u64>,

    pub body: String,

    #[belongs_to(key = user_id, references = id)]
    pub user: toasty::Deferred<User>,

    #[auto]
    pub created_at: jiff::Timestamp,

    #[auto]
    pub updated_at: jiff::Timestamp,
}
