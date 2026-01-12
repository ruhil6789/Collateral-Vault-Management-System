use actix_web::{web, App, HttpServer};
use dotenv::dotenv;
use sqlx::postgres::PgPoolOptions;

mod api;
mod db;
mod service;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    // Default to a local db if not set, for demo purposes, or panic.
    let database_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| "postgres://user:password@localhost/vault_db".to_string());
    
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await;

    // For now, if DB fails, we might just log it, but usually we panic.
    // Since I can't easily run postgres here, I'll handle the error gracefully or just expect it.
    let pool = match pool {
        Ok(p) => p,
        Err(e) => {
            eprintln!("Failed to connect to database: {}", e);
            return Ok(()); // Exit or panic
        }
    };

    println!("Starting server at http://127.0.0.1:8080");

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .configure(api::config)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
