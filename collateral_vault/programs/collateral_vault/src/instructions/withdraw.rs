use anchor_lang::prelude::*;
use anchor_spl::token::{self, Transfer, Token, TokenAccount};
use crate::state::{CollateralVault, WithdrawEvent};
use crate::errors::ErrorCode;

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(
        mut,
        seeds = [b"vault", user.key().as_ref()],
        bump = vault.bump,
        has_one = owner,
        has_one = token_account,
    )]
    pub vault: Account<'info, CollateralVault>,
    #[account(mut)]
    pub user_token_account: Account<'info, TokenAccount>,
    #[account(mut)]
    pub vault_token_account: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    require!(amount > 0, ErrorCode::InvalidAmount);
    let vault = &mut ctx.accounts.vault;

    require!(vault.available_balance >= amount, ErrorCode::InsufficientAvailableBalance);

    // Update state first (Checks-Effects-Interactions)
    vault.total_balance = vault.total_balance.checked_sub(amount).ok_or(ErrorCode::Overflow)?;
    vault.available_balance = vault.available_balance.checked_sub(amount).ok_or(ErrorCode::Overflow)?;
    vault.total_withdrawn = vault.total_withdrawn.checked_add(amount).ok_or(ErrorCode::Overflow)?;

    // Transfer from vault to user
    let user_key = ctx.accounts.user.key();
    let seeds = &[
        b"vault",
        user_key.as_ref(),
        &[vault.bump],
    ];
    let signer = &[&seeds[..]];

    token::transfer(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.vault_token_account.to_account_info(),
                to: ctx.accounts.user_token_account.to_account_info(),
                authority: vault.to_account_info(),
            },
            signer
        ),
        amount
    )?;

    emit!(WithdrawEvent {
        user: ctx.accounts.user.key(),
        amount,
        new_balance: vault.total_balance,
        timestamp: Clock::get()?.unix_timestamp,
    });

    Ok(())
}
