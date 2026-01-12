# Collateral Vault Management System

## 1. System Architecture

The system consists of two main components:
1.  **Solana Smart Contract (Anchor Program)**: Manages the on-chain state of vaults, handles secure deposits/withdrawals via CPI to SPL Token program, and allows authorized programs to lock/unlock collateral.
2.  **Rust Backend Service**: Provides a REST API for the frontend/other services to interact with the vaults, tracks off-chain state in a PostgreSQL database, and monitors the blockchain for events.

### Vault Structure
- **CollateralVault (PDA)**: Stores the state (balances, owner, etc.).
- **Vault Token Account (PDA)**: An Associated Token Account (ATA) owned by the `CollateralVault` PDA. This holds the actual USDT.
- **VaultAuthority (PDA)**: Stores the list of authorized programs that can lock/unlock collateral.

### PDA Derivation
- **Vault**: `seeds = [b"vault", user_pubkey.as_ref()]`
- **Vault Authority**: `seeds = [b"authority"]`

## 2. Smart Contract Documentation

### Account Structures
- `CollateralVault`:
    - `owner`: Pubkey of the user.
    - `token_account`: Pubkey of the vault's ATA.
    - `total_balance`: Total USDT in the vault.
    - `locked_balance`: Amount locked by trading engine.
    - `available_balance`: Amount available for withdrawal or new positions.
    - `total_deposited`: Cumulative deposits.
    - `total_withdrawn`: Cumulative withdrawals.

### Instructions
1.  `initialize_vault`: Creates the `CollateralVault` account and the associated token account.
2.  `deposit`: Transfers USDT from user to vault. Uses CPI to SPL Token program.
3.  `withdraw`: Transfers USDT from vault to user. Verifies `available_balance`.
4.  `lock_collateral`: Locks a specified amount. Only callable by authorized programs.
5.  `unlock_collateral`: Unlocks a specified amount. Only callable by authorized programs.

## 3. SPL Token Integration

The program integrates with the SPL Token program for all fund transfers.
- **Deposits**: User signs a transfer instruction. The program invokes `token::transfer` via CPI.
- **Withdrawals**: The program signs a transfer instruction using the `CollateralVault` PDA seeds. The program invokes `token::transfer` via CPI.

## 4. Backend Service Documentation

### Module Architecture
- `api`: Actix-web handlers for REST endpoints.
- `db`: SQLx database interaction and schema.
- `service`: Business logic, Solana RPC interaction (`VaultManager`), and transaction building (`TransactionBuilder`).

### API Endpoints
- `POST /vault/initialize`: Initiate vault creation.
- `POST /vault/deposit`: Initiate deposit.
- `POST /vault/withdraw`: Initiate withdrawal.
- `GET /vault/balance/:user`: Get current balance.
- `GET /vault/transactions/:user`: Get transaction history.
- `GET /vault/tvl`: Get Total Value Locked.

### Database Schema
- `vaults`: Stores vault metadata and cached balances.
- `transactions`: Stores history of all operations.

## 5. Security Analysis

### Access Control
- **Withdrawals**: Only the `owner` of the vault can withdraw.
- **Lock/Unlock**: Only programs listed in `VaultAuthority` can call these instructions.
- **PDA Ownership**: The token account is owned by the `CollateralVault` PDA, ensuring only the program can move funds.

### Attack Surface
- **Reentrancy**: Anchor's checks and the atomic nature of instructions mitigate this.
- **Integer Overflow**: Checked arithmetic is used for all balance updates.
- **Unauthorized Access**: Strict signer checks and PDA validation.

### Best Practices
- **Atomic Operations**: State updates happen in the same transaction as token transfers.
- **Checks-Effects-Interactions**: State is updated before external calls (CPI) where possible, or strictly controlled.
