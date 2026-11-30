use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{transfer_checked, Mint, Token, TokenAccount, TransferChecked},
};

use crate::{
    constants::*,
    error::MarketplaceError,
    state::{Listing, Marketplace, SellerProfile},
};

#[derive(Accounts)]
pub struct CreateListing<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        mut,
        seeds = [MARKETPLACE_SEED],
        bump = marketplace.bump
    )]
    pub marketplace: Account<'info, Marketplace>,
    #[account(
        mut,
        seeds = [SELLER_SEED, seller_profile.owner.as_ref()],
        bump = seller_profile.bump,
        has_one = owner @ MarketplaceError::Unauthorized
    )]
    pub seller_profile: Account<'info, SellerProfile>,
    #[account(
        constraint = nft_mint.decimals == 0 && nft_mint.supply == 1 @ MarketplaceError::InvalidNft
    )]
    pub nft_mint: Account<'info, Mint>,
    #[account(
        mut,
        token::mint = nft_mint,
        token::authority = owner,
        constraint = owner_token_account.amount == 1 @ MarketplaceError::InvalidNft
    )]
    pub owner_token_account: Account<'info, TokenAccount>,
    #[account(
        init,
        payer = owner,
        space = 8 + Listing::INIT_SPACE,
        seeds = [
            LISTING_SEED,
            seller_profile.key().as_ref(),
            marketplace.next_listing_id.to_le_bytes().as_ref()
        ],
        bump
    )]
    pub listing: Account<'info, Listing>,
    #[account(
        init,
        payer = owner,
        associated_token::mint = nft_mint,
        associated_token::authority = listing
    )]
    pub vault: Account<'info, TokenAccount>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

pub fn handle_create_listing(ctx: Context<CreateListing>, price: u64) -> Result<()> {
    require!(price > 0, MarketplaceError::InvalidPrice);
    require!(
        ctx.accounts.seller_profile.active_listings < ctx.accounts.marketplace.max_active_listings,
        MarketplaceError::MaxListingsReached
    );

    let cpi_accounts = TransferChecked {
        from: ctx.accounts.owner_token_account.to_account_info(),
        mint: ctx.accounts.nft_mint.to_account_info(),
        to: ctx.accounts.vault.to_account_info(),
        authority: ctx.accounts.owner.to_account_info(),
    };
    transfer_checked(
        CpiContext::new(ctx.accounts.token_program.key(), cpi_accounts),
        1,
        0,
    )?;

    let profile_key = ctx.accounts.seller_profile.key();
    let owner_key = ctx.accounts.owner.key();
    let mint_key = ctx.accounts.nft_mint.key();
    let listing_id = ctx.accounts.marketplace.next_listing_id;

    let listing = &mut ctx.accounts.listing;
    listing.seller_profile = profile_key;
    listing.owner = owner_key;
    listing.nft_mint = mint_key;
    listing.listing_id = listing_id;
    listing.price = price;
    listing.created_at = Clock::get()?.unix_timestamp;
    listing.bump = ctx.bumps.listing;

    let profile = &mut ctx.accounts.seller_profile;
    profile.active_listings = profile
        .active_listings
        .checked_add(1)
        .ok_or(MarketplaceError::Overflow)?;
    profile.total_listings = profile
        .total_listings
        .checked_add(1)
        .ok_or(MarketplaceError::Overflow)?;

    let marketplace = &mut ctx.accounts.marketplace;
    marketplace.next_listing_id = marketplace
        .next_listing_id
        .checked_add(1)
        .ok_or(MarketplaceError::Overflow)?;
    Ok(())
}