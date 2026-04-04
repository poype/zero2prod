use actix_web::{web, HttpRequest, HttpResponse};
use serde::{Deserialize, Serialize};
use sqlx::types::chrono::{Utc};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct FormData {
    email: String,
    name: String,
}

// 订阅接口：插入数据到数据库
pub async fn subscribe(form: web::Form<FormData>, pool: web::Data<PgPool>) -> HttpResponse {
    // 1. 获取表单数据
    let name = form.name.clone();
    let email = form.email.clone();

    // 2. 执行 INSERT 语句，把数据存入 subscriptions 表
    let result = sqlx::query!(
        r#"
        INSERT INTO subscriptions (id, email, name, subscribed_at)
        VALUES ($1, $2, $3, $4)
        "#,
        Uuid::new_v4(),
        email,
        name,
        Utc::now(),
    )
    .execute(pool.as_ref())
    .await;

    // 3. 处理结果：成功/失败
    match result {
        Ok(_) => {
            println!("订阅成功！email: {}, name: {}", form.email, form.name);
            HttpResponse::Ok().finish()
        }
        Err(e) => {
            eprintln!("数据库插入失败：{:?}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

pub async fn get_subscriptions(req: HttpRequest, pool: web::Data<PgPool>) -> HttpResponse {
    let email = req.match_info().get("email").expect("email can not be None");
    println!("email: {}", email);

    // 2. 查询并映射为结构体
    let record = match sqlx::query_as!(
        Subscription,
        "SELECT email, name FROM subscriptions WHERE email = $1",
        email
    )
    .fetch_one(pool.as_ref())
    .await
    {
        Ok(r) => r,
        Err(sqlx::Error::RowNotFound) => return HttpResponse::NotFound().body("not found"),
        Err(_) => return HttpResponse::InternalServerError().finish(),
    };

    // 3. 返回 JSON
    HttpResponse::Ok().json(record)
}

#[derive(Serialize, Debug)]
struct Subscription {
    email: String,
    name: String,
}