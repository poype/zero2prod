use actix_web::{web, App, HttpResponse, HttpServer, Responder};

// web::scope给路由分组、加统一前缀
// 下面三个handler的url分别是：
// 1. /user/add
// 2. /user/delete
// 3. /user/show

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new().service(
            web::scope("/user")
                .route("/add", web::get().to(add_user))
                .route("/delete", web::get().to(delete_user))
                .route("/show", web::get().to(show_user))
        )
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}


async fn show_user() -> impl Responder {
    println!("show user");
    HttpResponse::Ok()
}

async fn delete_user() -> impl Responder {
    println!("delete user");
    HttpResponse::Ok()
}

async fn add_user() -> impl Responder {
    println!("add user");
    HttpResponse::Ok()
}