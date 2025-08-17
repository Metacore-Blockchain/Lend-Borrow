use anchor_lang::prelude::*;

pub const LENDING_MARKET_SIZE: usize = 128; // Must be a multiple of 8

/// Global configuration for the lending protocol.
/// 
/// Stores all market-wide settings and risk parameters needed for MVP.
/// Much simpler than production protocols but includes essential functionality.
#[account]
pub struct LendingMarket {
    /// Program version (for potential future upgrades)
    pub version: u8,
    
    /// PDA bump seed for deriving the market authority
    pub bump: u8,
    
    /// If true, new deposits and withdrawals are globally paused
    pub paused: bool,
    
    /// If true, new borrows are disabled (but deposits/withdrawals may still work)
    pub borrow_disabled: bool,
    
    /// Padding to align to 8 bytes
    pub padding1: [u8; 4],

    /// Admin / governance key for this lending market
    pub owner: Pubkey,

    /// UTF-8 string (null-padded) for quote currency, e.g. b"USD\0\0…"
    pub quote_currency: [u8; 32],

    /// Minimum deposit size in underlying (e.g. smallest unit of USDC) for first-time deposit
    pub min_initial_deposit: u64,

    /// Maximum total outstanding borrow value across the protocol, denominated in the quote currency (e.g. USD)
    pub global_borrow_cap_usd: u64,

    /// Global loan-to-value percentage (e.g. 75 means users can borrow up to 75% of collateral value)
    pub global_ltv_pct: u8,
    
    /// Global liquidation threshold percentage (e.g. 85 means positions above 85% LTV can be liquidated)
    pub global_liquidation_threshold_pct: u8,
    
    /// Maximum debt close factor percentage (e.g. 50 means liquidator can close up to 50% of debt in one tx)
    pub liquidation_close_factor_pct: u8,
    
    /// Liquidation bonus in basis points (e.g. 500 = 5% bonus to liquidator)
    pub liquidation_bonus_bps: u16,
    
    /// Padding to align to 8 bytes
    pub padding2: [u8; 3],

    /// Oracle program ID for price feeds
    pub oracle_program_id: Pubkey,
}

impl LendingMarket {
    pub const LEN: usize = 8 + // discriminator
        1 + // version
        1 + // bump
        1 + // paused
        1 + // borrow_disabled
        4 + // padding1
        32 + // owner
        32 + // quote_currency
        8 + // min_initial_deposit
        8 + // global_borrow_cap_usd
        1 + // global_ltv_pct
        1 + // global_liquidation_threshold_pct
        1 + // liquidation_close_factor_pct
        2 + // liquidation_bonus_bps
        3 + // padding2
        32; // oracle_program_id = 136 bytes total

    /// Initialize the LendingMarket with basic parameters.  
    /// This should be called exactly once, by the admin, upon account creation.
    pub fn initialize(
        &mut self,
        owner: Pubkey,
        quote_currency: [u8; 32],
        bump: u8,
        min_initial_deposit: u64,
        global_borrow_cap_usd: u64,
        global_ltv_pct: u8,
        global_liquidation_threshold_pct: u8,
        liquidation_close_factor_pct: u8,
        liquidation_bonus_bps: u16,
        oracle_program_id: Pubkey,
    ) {
        self.version = 1;
        self.bump = bump;
        self.paused = false;
        self.borrow_disabled = false;
        self.padding1 = [0; 4];
        self.owner = owner;
        self.quote_currency = quote_currency;
        self.min_initial_deposit = min_initial_deposit;
        self.global_borrow_cap_usd = global_borrow_cap_usd;
        self.global_ltv_pct = global_ltv_pct;
        self.global_liquidation_threshold_pct = global_liquidation_threshold_pct;
        self.liquidation_close_factor_pct = liquidation_close_factor_pct;
        self.liquidation_bonus_bps = liquidation_bonus_bps;
        self.padding2 = [0; 3];
        self.oracle_program_id = oracle_program_id;
    }

    /// Convenience: returns true if the market is currently paused for deposits/withdrawals
    pub fn is_paused(&self) -> bool {
        self.paused
    }

    /// Convenience: returns true if new borrows are disabled
    pub fn is_borrow_disabled(&self) -> bool {
        self.borrow_disabled
    }
    
    /// Set the paused state (only owner can call this)
    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }
    
    /// Set the borrow disabled state (only owner can call this)
    pub fn set_borrow_disabled(&mut self, disabled: bool) {
        self.borrow_disabled = disabled;
    }
    
    /// Update global risk parameters (only owner can call this)
    pub fn update_risk_params(
        &mut self,
        global_ltv_pct: Option<u8>,
        global_liquidation_threshold_pct: Option<u8>,
        liquidation_close_factor_pct: Option<u8>,
        liquidation_bonus_bps: Option<u16>,
    ) {
        if let Some(ltv) = global_ltv_pct {
            self.global_ltv_pct = ltv;
        }
        if let Some(threshold) = global_liquidation_threshold_pct {
            self.global_liquidation_threshold_pct = threshold;
        }
        if let Some(close_factor) = liquidation_close_factor_pct {
            self.liquidation_close_factor_pct = close_factor;
        }
        if let Some(bonus) = liquidation_bonus_bps {
            self.liquidation_bonus_bps = bonus;
        }
    }
    
    /// Get quote currency as a string (helper function)
    pub fn quote_currency_str(&self) -> String {
        String::from_utf8_lossy(&self.quote_currency)
            .trim_end_matches('\0')
            .to_string()
    }
}

impl Default for LendingMarket {
    fn default() -> Self {
        Self {
            version: 1,
            bump: 0,
            paused: false,
            borrow_disabled: false,
            padding1: [0; 4],
            owner: Pubkey::default(),
            quote_currency: *b"USD\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0", // "USD" with null padding
            min_initial_deposit: 1_000_000, // 1 USDC (6 decimals)
            global_borrow_cap_usd: 10_000_000_000_000, // 10M USD
            global_ltv_pct: 75, // 75% LTV
            global_liquidation_threshold_pct: 80, // 80% liquidation threshold
            liquidation_close_factor_pct: 50, // 50% max close
            liquidation_bonus_bps: 500, // 5% liquidation bonus
            padding2: [0; 3],
            oracle_program_id: Pubkey::default(),
        }
    }
}

/// Parameters for initializing a lending market
pub struct InitLendingMarketParams {
    pub bump_seed: u8,
    pub lending_market_owner: Pubkey,
    pub quote_currency: [u8; 32],
}
