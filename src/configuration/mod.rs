use config::Config;
use serde::Deserialize;


#[derive(Deserialize, Debug)]
pub struct AppConfig {
    pub database: DatabaseConfig,
    pub application_port: u16,
}

#[derive(Deserialize, Debug)]
pub struct DatabaseConfig {
    pub username: String,
    pub password: String,
    pub port: u16,
    pub host: String,
    pub database_name: String,
}

impl DatabaseConfig {
    pub fn connection_string(&self) -> String {
        format!("postgres://{}:{}@{}:{}/{}",
                self.username, self.password, self.host, self.port, self.database_name)
    }
}

pub fn get_config() -> Result<AppConfig, config::ConfigError> {
    let config = Config::builder()
        .add_source(config::File::with_name("config/app.yml"))
        .build()?;

    config.try_deserialize()
}