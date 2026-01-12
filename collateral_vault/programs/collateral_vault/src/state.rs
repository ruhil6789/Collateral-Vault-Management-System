use anchor_lang::prelude::*;

#[account]
pub struct CollateralVault {
    pub owner: Pubkey,
    pub token_account: Pubkey,
    pub total_balance: u64,
    pub locked_balance: u64,
    pub available_balance: u64,
    pub total_deposited: u64,
    pub total_withdrawn: u64,
    pub created_at: i64,
    pub bump: u8,
}

impl CollateralVault {
    // Discriminator (8) + Pubkey (32) + Pubkey (32) + u64 (8) * 5 + i64 (8) + u8 (1)
    pub const LEN: usize = 8 + 32 + 32 + 8 + 8 + 8 + 8 + 8 + 8 + 1;
}

#[account]
pub struct VaultAuthority {
    // We might need to limit the vector size for space calculation, 
    // but for now let's assume a fixed max or handle it dynamically if needed.
    // For simplicity in this example, we might just store the bump or a fixed list.
    // The user spec says Vec<Pubkey>, which is tricky in accounts without realloc.
    // We'll assume a max of 10 programs for now.
    pub authorized_programs: Vec<Pubkey>, 
    pub bump: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq)]
pub enum TransactionType {
    Deposit,
    Withdrawal,
    Lock,
    Unlock,
    Transfer,
}

// Events
#[event]
pub struct DepositEvent {
    pub user: Pubkey,
    pub amount: u64,
    pub new_balance: u64,
    pub timestamp: i64,
}

#[event]
pub struct WithdrawEvent {
    pub user: Pubkey,
    pub amount: u64,
    pub new_balance: u64,
    pub timestamp: i64,
}

#[event]
pub struct LockEvent {
    pub user: Pubkey,
    pub amount: u64,
    pub locked_balance: u64,
    pub timestamp: i64,
}

#[event]
pub struct UnlockEvent {
    pub user: Pubkey,
    pub amount: u64,
    pub locked_balance: u64,
    pub timestamp: i64,
}
