use actix_web::{App, HttpResponse, HttpServer, Responder, web, guard};

// web::scope给路由分组、加统一前缀
// 下面三个handler的url分别是：
// 1. /user/add
// 2. /user/delete
// 3. /user/show


// 可以为不同的scope分别提供专属的data，不同的scope可以有不同的data
// 下面定义了两个scope，每个scope有不同的AppState。同一个scope下的handler共享同一个AppState对象

// HttpServer accepts an application factory rather than an application instance.
// An HttpServer constructs an application instance for each thread.
// 之前的代码，AppState会被创建多次，创建次数 = 工作线程数量。
// 为了确保AppState对象只会被创建一次，将state对象提到HttpServer的闭包外面创建。

// guard is a simple function that accepts a request object reference and returns true or false.
// guard用于条件匹配路由，满足规则才会进入对应路由
// Host实现了Guard trait，下面加了Host guard限制，只有通过localhost才能请求资源，如果换成127.0.0.1会返回404

// HttpServer 会自动启动若干个 HTTP 工作线程，默认情况下，工作线程的数量与系统的物理 CPU 核心数一致。
// 可通过 HttpServer::workers() 方法手动覆盖该默认值。
// each thread receive a separate application instance to handle requests.
// Application state is not shared between the threads, and handlers are free to manipulate their
// copy of the state with no concurrency concerns.
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let app_state_1 = web::Data::new(AppState {
        app_name: String::from("TEST_ONE"),
    });
    let app_state_2 = web::Data::new(AppState {
        app_name: String::from("TEST_TWO"),
    });

    HttpServer::new(move || {
        App::new()
            .service(
                web::scope("/user")
                    .guard(guard::Host("localhost"))
                    .app_data(app_state_1.clone())
                    .route("/add", web::get().to(add_user))
                    .route("/delete", web::get().to(delete_user))
                    .route("/show", web::get().to(show_user)),
            )
            .service(
                web::scope("/order")
                    .app_data(app_state_2.clone())
                    .route("/show", web::get().to(show_order)),
            )
    })
    .workers(1)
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
