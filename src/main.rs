use actix_web::{App, HttpServer, web};
use std::io::Result;
use routes::health_check::{health_check, greet};
use routes::subscriptions::subscribe;

mod routes;

#[tokio::main]
async fn main() -> Result<()> {
    HttpServer::new(|| {
        App::new()
            .route("/", web::get().to(greet))
            .route("/{name}", web::get().to(greet))
            .route("/health_check", web::post().to(health_check))
            .route("/subscriptions", web::post().to(subscribe))

    })
    .bind("127.0.0.1:8088")?
    .run()
    .await
}
// HttpServer handles all transport level concerns. App is where all your application logic lives.