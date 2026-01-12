use actix_web::web;

pub mod handlers;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/vault")
            .route("/initialize", web::post().to(handlers::initialize_vault))
            .route("/deposit", web::post().to(handlers::deposit))
            .route("/withdraw", web::post().to(handlers::withdraw))
            .route("/balance/{user}", web::get().to(handlers::get_balance))
            .route("/transactions/{user}", web::get().to(handlers::get_transactions))
            .route("/tvl", web::get().to(handlers::get_tvl))
    );
}
