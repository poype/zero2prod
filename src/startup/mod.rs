use crate::routes::health_check::{greet, health_check};
use crate::routes::subscriptions::{subscribe, get_subscriptions};
use actix_web::{web, App, HttpServer};
use sqlx::PgPool;
use std::io::Error;

pub async fn run(bind_addr: String, pool: PgPool) -> Result<(), Error> {
    let pool = web::Data::new(pool);

    HttpServer::new(move || {
        App::new()
            .route("/", web::get().to(greet))
            .route("/{name}", web::get().to(greet))
            .route("/health_check", web::post().to(health_check))
            .route("/subscriptions", web::post().to(subscribe))
            .route("/get_subscription/{email}", web::get().to(get_subscriptions))
            .app_data(pool.clone())
    })
    .bind(bind_addr)?
    .run()
    .await
}

// HttpServer handles all transport level concerns. App is where all your application logic lives.
