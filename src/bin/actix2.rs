use actix_web::{App, HttpResponse, HttpServer, Responder, web};

// web::scope给路由分组、加统一前缀
// 下面三个handler的url分别是：
// 1. /user/add
// 2. /user/delete
// 3. /user/show


// 可以为不同的scope分别提供专属的data，不同的scope可以有不同的data
// 下面定义了两个scope，每个scope有不同的AppState。同一个scope下的handler共享同一个AppState对象
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .service(
                web::scope("/user")
                    .app_data(web::Data::new(AppState {
                        app_name: String::from("TEST_ONE"),
                    }))
                    .route("/add", web::get().to(add_user))
                    .route("/delete", web::get().to(delete_user))
                    .route("/show", web::get().to(show_user)),
            )
            .service(
                web::scope("/order")
                    .app_data(web::Data::new(AppState {
                        app_name: String::from("TEST_TWO"),
                    }))
                    .route("/show", web::get().to(show_order)),
            )
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}

struct AppState {
    app_name: String,
}

async fn show_user(data: web::Data<AppState>) -> impl Responder {
    println!("show user {}", data.app_name);
    HttpResponse::Ok()
}

async fn delete_user(data: web::Data<AppState>) -> impl Responder {
    println!("delete user {}", data.app_name);
    HttpResponse::Ok()
}

async fn add_user(data: web::Data<AppState>) -> impl Responder {
    println!("add user {}", data.app_name);
    HttpResponse::Ok()
}

async fn show_order(data: web::Data<AppState>) -> impl Responder {
    println!("show order {}", data.app_name);
    HttpResponse::Ok()
}
