use actix_web::{web, HttpResponse, Responder};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

#[derive(Deserialize)]
pub struct InitializeRequest {
    pub user: String,
}

#[derive(Deserialize)]
pub struct DepositRequest {
    pub user: String,
    pub amount: u64,
}

#[derive(Deserialize)]
pub struct WithdrawRequest {
    pub user: String,
    pub amount: u64,
}

pub async fn initialize_vault(
    pool: web::Data<PgPool>,
    req: web::Json<InitializeRequest>,
) -> impl Responder {
    // In a real app, this would call the service layer to interact with Solana
    // and store the pending state in the DB.
    HttpResponse::Ok().json(serde_json::json!({
        "status": "success",
        "message": "Vault initialization initiated",
        "user": req.user
    }))
}

pub async fn deposit(
    pool: web::Data<PgPool>,
    req: web::Json<DepositRequest>,
) -> impl Responder {
    HttpResponse::Ok().json(serde_json::json!({
        "status": "success",
        "message": "Deposit initiated",
        "amount": req.amount
    }))
}

pub async fn withdraw(
    pool: web::Data<PgPool>,
    req: web::Json<WithdrawRequest>,
) -> impl Responder {
    HttpResponse::Ok().json(serde_json::json!({
        "status": "success",
        "message": "Withdrawal initiated",
        "amount": req.amount
    }))
}

pub async fn get_balance(
    pool: web::Data<PgPool>,
    path: web::Path<String>,
) -> impl Responder {
    let user = path.into_inner();
    // Query DB or on-chain
    HttpResponse::Ok().json(serde_json::json!({ 
        "user": user, 
        "total_balance": 1000,
        "available_balance": 500,
        "locked_balance": 500
    }))
}

pub async fn get_transactions(
    pool: web::Data<PgPool>,
    path: web::Path<String>,
) -> impl Responder {
    let user = path.into_inner();
    HttpResponse::Ok().json(serde_json::json!([
        {
            "type": "Deposit",
            "amount": 1000,
            "timestamp": 1678888888
        }
    ]))
}

pub async fn get_tvl(
    pool: web::Data<PgPool>,
) -> impl Responder {
    HttpResponse::Ok().json(serde_json::json!({ "tvl": 1000000 }))
}
