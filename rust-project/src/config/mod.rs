use std::env;

/// Application configuration loaded from environment variables.
#[derive(Debug, Clone)]
pub struct Config {
    pub app_host: String,
    pub app_port: u16,
    pub database_url: String,
    pub jwt_secret: String,
}

impl Config {
    /// `.env` (যদি থাকে) এবং সিস্টেম এনভায়রনমেন্ট থেকে কনফিগ লোড করে।
    pub fn from_env() -> Result<Self, String> {
        // .env ফাইল না থাকলেও (যেমন প্রোডাকশন/ডকারে) এরর দেবে না
        dotenvy::dotenv().ok();

        let app_host = env::var("APP_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());

        let app_port = env::var("APP_PORT")
            .unwrap_or_else(|_| "3000".to_string())
            .parse::<u16>()
            .map_err(|_| "APP_PORT অবশ্যই একটি বৈধ পোর্ট নম্বর (0-65535) হতে হবে".to_string())?;

        let database_url = env::var("DATABASE_URL")
            .map_err(|_| "DATABASE_URL এনভায়রনমেন্ট ভ্যারিয়েবল সেট করা নেই".to_string())?;

        let jwt_secret = env::var("JWT_SECRET")
            .map_err(|_| "JWT_SECRET এনভায়রনমেন্ট ভ্যারিয়েবল সেট করা নেই".to_string())?;

        Ok(Self {
            app_host,
            app_port,
            database_url,
            jwt_secret,
        })
    }

    /// `127.0.0.1:3000` ফরম্যাটে সার্ভারের ঠিকানা রিটার্ন করে।
    pub fn server_addr(&self) -> String {
        format!("{}:{}", self.app_host, self.app_port)
    }
}
