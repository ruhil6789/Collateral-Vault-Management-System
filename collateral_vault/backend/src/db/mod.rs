use sqlx::postgres::PgPool;
use anyhow::Result;

pub async fn init_db(pool: &PgPool) -> Result<()> {
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS vaults (
            owner VARCHAR(44) PRIMARY KEY,
            vault_address VARCHAR(44) NOT NULL,
            token_account VARCHAR(44) NOT NULL,
            total_balance BIGINT DEFAULT 0,
            locked_balance BIGINT DEFAULT 0,
            available_balance BIGINT DEFAULT 0,
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
            updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
        );

        CREATE TABLE IF NOT EXISTS transactions (
            id SERIAL PRIMARY KEY,
            vault_owner VARCHAR(44) REFERENCES vaults(owner),
            tx_hash VARCHAR(88) NOT NULL,
            tx_type VARCHAR(20) NOT NULL,
            amount BIGINT NOT NULL,
            status VARCHAR(20) DEFAULT 'Pending',
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
        );
        "#
    )
    .execute(pool)
    .await?;
    Ok(())
}
