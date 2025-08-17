/// Seed for lending market authority PDA
pub const LENDING_MARKET_AUTH: &[u8] = b"lending_market_auth";

/// Seed for lending market PDA
pub const LENDING_MARKET: &[u8] = b"lending_market";

/// Seed for reserve PDA
pub const RESERVE: &[u8] = b"reserve";

/// Seed for liquidity supply vault PDA
pub const LIQUIDITY_SUPPLY: &[u8] = b"liquidity_supply";

/// Seed for collateral mint PDA
pub const COLLATERAL_MINT: &[u8] = b"collateral_mint";

/// Seed for collateral supply vault PDA
pub const COLLATERAL_SUPPLY: &[u8] = b"collateral_supply";

/// Seed for obligation PDA
pub const OBLIGATION: &[u8] = b"obligation";

/// Helper functions for common PDA derivations
use anchor_lang::prelude::*;

/// Get lending market PDA
pub fn get_lending_market_pda(program_id: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[LENDING_MARKET], program_id)
}

/// Get lending market authority PDA
pub fn get_lending_market_authority_pda(program_id: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[LENDING_MARKET_AUTH], program_id)
}

/// Get reserve PDA
pub fn get_reserve_pda(lending_market: &Pubkey, token_mint: &Pubkey, program_id: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[RESERVE, lending_market.as_ref(), token_mint.as_ref()],
        program_id,
    )
}

/// Get liquidity supply vault PDA
pub fn get_liquidity_supply_pda(lending_market: &Pubkey, token_mint: &Pubkey, program_id: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[LIQUIDITY_SUPPLY, lending_market.as_ref(), token_mint.as_ref()],
        program_id,
    )
}

/// Get collateral mint PDA
pub fn get_collateral_mint_pda(lending_market: &Pubkey, token_mint: &Pubkey, program_id: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[COLLATERAL_MINT, lending_market.as_ref(), token_mint.as_ref()],
        program_id,
    )
}

/// Get collateral supply vault PDA
pub fn get_collateral_supply_pda(lending_market: &Pubkey, token_mint: &Pubkey, program_id: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[COLLATERAL_SUPPLY, lending_market.as_ref(), token_mint.as_ref()],
        program_id,
    )
}

/// Get obligation PDA
pub fn get_obligation_pda(user: &Pubkey, lending_market: &Pubkey, program_id: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[OBLIGATION, user.as_ref(), lending_market.as_ref()],
        program_id,
    )
}
