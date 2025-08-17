use anchor_lang::prelude::*;
use crate::state::LendingMarket;

/// Pause the lending market (admin only)
pub fn process_pause_market(ctx: Context<PauseMarket>) -> Result<()> {
    let lending_market = &mut ctx.accounts.lending_market;
    lending_market.set_paused(true);

    msg!("Lending market paused");
    Ok(())
}

/// Unpause the lending market (admin only)
pub fn process_unpause_market(ctx: Context<UnpauseMarket>) -> Result<()> {
    let lending_market = &mut ctx.accounts.lending_market;
    lending_market.set_paused(false);

    msg!("Lending market unpaused");
    Ok(())
}

#[derive(Accounts)]
pub struct PauseMarket<'info> {
    /// The market authority/admin
    pub authority: Signer<'info>,

    /// The lending market to pause
    #[account(
        mut,
        constraint = lending_market.owner == authority.key()
    )]
    pub lending_market: Account<'info, LendingMarket>,
}

#[derive(Accounts)]
pub struct UnpauseMarket<'info> {
    /// The market authority/admin
    pub authority: Signer<'info>,

    /// The lending market to unpause
    #[account(
        mut,
        constraint = lending_market.owner == authority.key()
    )]
    pub lending_market: Account<'info, LendingMarket>,
} 