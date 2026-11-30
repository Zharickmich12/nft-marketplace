pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("9YhqwzbhzNwYHF3TRK99HJgYJFiDPEJ6R3wufuSNUFVZ");

#[program]
pub mod nft_marketplace {
    use super::*;

    pub fn initialize_marketplace(
        ctx: Context<InitializeMarketplace>,
        max_active_listings: u64,
    ) -> Result<()> {
        crate::instructions::initialize_marketplace::handle_initialize_marketplace(
            ctx,
            max_active_listings,
        )
    }

    pub fn create_seller_profile(ctx: Context<CreateSellerProfile>) -> Result<()> {
        crate::instructions::create_seller_profile::handle_create_seller_profile(ctx)
    }
}