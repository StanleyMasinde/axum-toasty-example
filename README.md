## Dummy Twitter 
> This is a repo testing out the [Toasty ORM](https://github.com/tokio-rs/toasty) + [Axum](https://github.com/tokio-rs/axum). It can serve as an example on how to use it.


### Features
1. Tweet CRUD endpoints
2. Migrations

### Running 
- Configure the database. This project is opionated and is using MySQL despite Toasty ORM supporting more databases.
```shell
export CONNECTION_STRING="mysql://stanley:stanley@localhost:3306/twitter"
```
Make sure you use your actual connection string. The above is an example.

- Run the database migrations 
```shell
cargo run --bin cli -- migration apply
```

### Please Note 
This is was me trying to play around with Axum + Toasty to see if I'm ready to use the stack in real projects. 
*Verdict*: It can run in production.
*The downside*: Using a language like Rust means you'll be spending time upfront figiting fire. Progress might feel slow. 
*However*: I've been burnt before with the ship fast break things ethos. I've had to handle complex state machines with a language that would compile `"5" + 5`. You ship fast then spend 
Your Friday's debugging instead of watching [Black and Blue](https://www.imdb.com/title/tt7390646/)

### Is it done?
No, I'm gonna deploy the API and keep on adding features whenever I feel bored. 
I'd love to have 

- Auth 
- Tweets tied to actual users 
- Limit tweets to the original 180
- A newsfeed
- Content negotiation
- Media
- Refactor

If you are looking to contribute, maybe you are new to Rust and other projects are daunting, this is a good place to start. Pick any of the above and I'll merge.
*No Clankers*: This is a fun project. Clankers are for chasing money fast. Every single line of code here needs to be human written. If you have to use a clanker, use it as 
as search engine not in agentic mode. 
