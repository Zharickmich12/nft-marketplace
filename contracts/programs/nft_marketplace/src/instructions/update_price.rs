use anchor_lang::prelude::*;

use crate::{
    constants::*,
    error::MarketplaceError,
    state::{Listing, SellerProfile},
};

#[derive(Accounts)]
pub struct UpdatePrice<'info> {
    pub owner: Signer<'info>,
    #[account(
        seeds = [SELLER_SEED, seller_profile.owner.as_ref()],
        bump = seller_profile.bump,
        has_one = owner @ MarketplaceError::Unauthorized
    )]
    pub seller_profile: Account<'info, SellerProfile>,
    #[account(
        mut,
        seeds = [
            LISTING_SEED,
            listing.seller_profile.as_ref(),
            listing.listing_id.to_le_bytes().as_ref()
        ],
        bump = listing.bump,
        constraint = listing.seller_profile == seller_profile.key()
            @ MarketplaceError::ListingProfileMismatch
    )]
    pub listing: Account<'info, Listing>,
}

pub fn handle_update_price(ctx: Context<UpdatePrice>, new_price: u64) -> Result<()> {
    require!(new_price > 0, MarketplaceError::InvalidPrice);
    ctx.accounts.listing.price = new_price;
    Ok(())
}