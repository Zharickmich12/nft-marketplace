use anchor_lang::prelude::*;

use crate::{constants::*, error::MarketplaceError, state::SellerProfile};

#[derive(Accounts)]
pub struct CloseSellerProfile<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        mut,
        close = owner,
        seeds = [SELLER_SEED, seller_profile.owner.as_ref()],
        bump = seller_profile.bump,
        has_one = owner @ MarketplaceError::Unauthorized,
        constraint = seller_profile.active_listings == 0
            @ MarketplaceError::ProfileHasActiveListings
    )]
    pub seller_profile: Account<'info, SellerProfile>,
}

pub fn handle_close_seller_profile(_ctx: Context<CloseSellerProfile>) -> Result<()> {
    Ok(())
}