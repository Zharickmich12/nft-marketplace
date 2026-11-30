use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Marketplace {
    pub authority: Pubkey,
    pub next_seller_id: u64,
    pub next_listing_id: u64,
    pub max_active_listings: u64,
    pub bump: u8,
}
