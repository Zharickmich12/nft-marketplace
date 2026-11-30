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

    pub fn create_listing(ctx: Context<CreateListing>, price: u64) -> Result<()> {
        crate::instructions::create_listing::handle_create_listing(ctx, price)
    }

    pub fn update_price(ctx: Context<UpdatePrice>, new_price: u64) -> Result<()> {
        crate::instructions::update_price::handle_update_price(ctx, new_price)
    }

    pub fn cancel_listing(ctx: Context<CancelListing>) -> Result<()> {
        crate::instructions::cancel_listing::handle_cancel_listing(ctx)
    }

    pub fn close_seller_profile(ctx: Context<CloseSellerProfile>) -> Result<()> {
        crate::instructions::close_seller_profile::handle_close_seller_profile(ctx)
    }
}