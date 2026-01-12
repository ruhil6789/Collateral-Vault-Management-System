use anchor_lang::prelude::*;
use crate::state::{CollateralVault, VaultAuthority, LockEvent};
use crate::errors::ErrorCode;

#[derive(Accounts)]
pub struct LockCollateral<'info> {
    #[account(mut)]
    pub vault: Account<'info, CollateralVault>,
    
    pub authority: Signer<'info>,

    #[account(
        seeds = [b"authority"],
        bump = vault_authority.bump,
    )]
    pub vault_authority: Account<'info, VaultAuthority>,
}

pub fn handler(ctx: Context<LockCollateral>, amount: u64) -> Result<()> {
    // Verify authority
    require!(
        ctx.accounts.vault_authority.authorized_programs.contains(ctx.accounts.authority.key), 
        ErrorCode::Unauthorized
    );

    let vault = &mut ctx.accounts.vault;
    require!(vault.available_balance >= amount, ErrorCode::InsufficientAvailableBalance);

    vault.available_balance = vault.available_balance.checked_sub(amount).ok_or(ErrorCode::Overflow)?;
    vault.locked_balance = vault.locked_balance.checked_add(amount).ok_or(ErrorCode::Overflow)?;

    emit!(LockEvent {
        user: vault.owner,
        amount,
        locked_balance: vault.locked_balance,
        timestamp: Clock::get()?.unix_timestamp,
    });

    Ok(())
}
