use actix_web::{App, HttpRequest, HttpServer, Responder, web, HttpResponse};
use std::io::Result;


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

async fn subscribe(_form: web::Form<FormData>) -> HttpResponse {
    println!("subscribe called, {}, {}", _form.email, _form.name);
    HttpResponse::Ok().finish()
}

#[derive(serde::Deserialize)]
struct FormData {
    email: String,
    name: String,
}

async fn greet(req: HttpRequest) -> impl Responder {
    let name = req.match_info().get("name").unwrap_or("World");
    format!("Hello {}", &name)
}

async fn health_check(_req: HttpRequest) -> impl Responder {
    HttpResponse::Ok()
}

// HttpServer handles all transport level concerns. App is where all your application logic lives.