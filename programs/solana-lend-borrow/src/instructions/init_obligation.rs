use anchor_lang::prelude::*;
use crate::{
    state::{Obligation, LendingMarket},
    utils::seeds::OBLIGATION,
};

/// Initialize a new obligation for a user
pub fn process_init_obligation(ctx: Context<InitObligation>) -> Result<()> {
    let clock = Clock::get()?;
    let obligation = &mut ctx.accounts.obligation;
    let lending_market = &ctx.accounts.lending_market;
    let owner = ctx.accounts.owner.key();

    // Initialize the obligation
    obligation.init(lending_market.key(), owner, clock.slot);

    msg!("Obligation initialized for user: {}", owner);

    Ok(())
}

#[derive(Accounts)]
pub struct InitObligation<'info> {
    /// The user who will own this obligation
    #[account(mut)]
    pub owner: Signer<'info>,

    /// The lending market this obligation belongs to
    #[account(
        constraint = !lending_market.is_paused()
    )]
    pub lending_market: Account<'info, LendingMarket>,

    /// The obligation account to be initialized
    #[account(
        init,
        payer = owner,
        space = Obligation::LEN,
        seeds = [OBLIGATION, owner.key().as_ref(), lending_market.key().as_ref()],
        bump,
    )]
    pub obligation: Account<'info, Obligation>,

    /// System program for account creation
    pub system_program: Program<'info, System>,
} 