use anchor_lang::prelude::*;

use crate::{constants::*, error::MarketplaceError, state::Marketplace};

#[derive(Accounts)]
pub struct InitializeMarketplace<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(
        init,
        payer = authority,
        space = 8 + Marketplace::INIT_SPACE,
        seeds = [MARKETPLACE_SEED],
        bump
    )]
    pub marketplace: Account<'info, Marketplace>,
    pub system_program: Program<'info, System>,
}

pub fn handle_initialize_marketplace(
    ctx: Context<InitializeMarketplace>,
    max_active_listings: u64,
) -> Result<()> {
    require!(max_active_listings > 0, MarketplaceError::InvalidMaxListings);

    let marketplace = &mut ctx.accounts.marketplace;
    marketplace.authority = ctx.accounts.authority.key();
    marketplace.next_seller_id = 1;
    marketplace.next_listing_id = 1;
    marketplace.max_active_listings = max_active_listings;
    marketplace.bump = ctx.bumps.marketplace;
    Ok(())
}