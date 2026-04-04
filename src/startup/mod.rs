use crate::routes::health_check::{greet, health_check};
use crate::routes::subscriptions::subscribe;
use actix_web::{App, HttpServer, web};
use sqlx::PgConnection;
use std::io::Error;

pub async fn run(bind_addr: String, connection: PgConnection) -> Result<(), Error> {
    let connection = web::Data::new(connection);

    HttpServer::new(move || {
        App::new()
            .route("/", web::get().to(greet))
            .route("/{name}", web::get().to(greet))
            .route("/health_check", web::post().to(health_check))
            .route("/subscriptions", web::post().to(subscribe))
            .app_data(connection.clone())
    })
    .bind(bind_addr)?
    .run()
    .await
}

// HttpServer handles all transport level concerns. App is where all your application logic lives.
