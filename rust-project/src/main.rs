use taskforge_api::{build_app, config::Config};
use tokio::net::TcpListener;
use tracing_subscriber::{EnvFilter, fmt};

#[tokio::main]
async fn main() {
    // ১. লগিং চালু করা
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("taskforge_api=debug,info"));
    fmt().with_env_filter(filter).init();

    // ২. .env থেকে HOST ও PORT লোড করা
    let config = Config::from_env().expect("Failed to load configuration");
    let addr = config.server_addr();

    // ৩. lib.rs থেকে পুরো অ্যাপ রাউটার নিয়ে পোর্টে চালু করা
    let app = build_app();
    let listener = TcpListener::bind(&addr)
        .await
        .expect("Failed to bind TCP listener");

    tracing::info!("TaskForge API server running at http://{}", addr);

    // ৪. সার্ভার রান রাখা
    axum::serve(listener, app).await.expect("Server error");
}
