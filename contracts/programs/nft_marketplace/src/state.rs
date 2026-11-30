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

#[account]
#[derive(InitSpace)]
pub struct SellerProfile {
    pub owner: Pubkey,
    pub seller_id: u64,
    pub active_listings: u64,
    pub total_listings: u64,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Listing {
    pub seller_profile: Pubkey,
    pub owner: Pubkey,
    pub nft_mint: Pubkey,
    pub listing_id: u64,
    pub price: u64,
    pub created_at: i64,
    pub bump: u8,
}