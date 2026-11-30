use anchor_lang::prelude::*;

use crate::{
    constants::*,
    error::MarketplaceError,
    state::{Marketplace, SellerProfile},
};

#[derive(Accounts)]
pub struct CreateSellerProfile<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        mut,
        seeds = [MARKETPLACE_SEED],
        bump = marketplace.bump
    )]
    pub marketplace: Account<'info, Marketplace>,
    #[account(
        init,
        payer = owner,
        space = 8 + SellerProfile::INIT_SPACE,
        seeds = [SELLER_SEED, owner.key().as_ref()],
        bump
    )]
    pub seller_profile: Account<'info, SellerProfile>,
    pub system_program: Program<'info, System>,
}

pub fn handle_create_seller_profile(ctx: Context<CreateSellerProfile>) -> Result<()> {
    let owner = ctx.accounts.owner.key();
    let marketplace = &mut ctx.accounts.marketplace;
    let profile = &mut ctx.accounts.seller_profile;

    profile.owner = owner;
    profile.seller_id = marketplace.next_seller_id;
    profile.active_listings = 0;
    profile.total_listings = 0;
    profile.bump = ctx.bumps.seller_profile;

    marketplace.next_seller_id = marketplace
        .next_seller_id
        .checked_add(1)
        .ok_or(MarketplaceError::Overflow)?;
    Ok(())
}