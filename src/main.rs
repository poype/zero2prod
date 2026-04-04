use configuration::get_config;
use sqlx::{Connection, PgConnection};
use startup::run;

mod routes;
mod configuration;
mod startup;

#[tokio::main]
async fn main() {
    let app_config = get_config().expect("Failed to read configuration");
    let bind_addr = format!("127.0.0.1:{}", app_config.application_port);
    let db_conn = PgConnection::connect(&app_config.database.connection_string())
                                            .await
                                            .expect("Failed to connect to database");
    run(bind_addr, db_conn).await.expect("startup fail");
}