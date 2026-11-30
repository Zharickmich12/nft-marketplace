use anchor_lang::prelude::*;
use anchor_spl::token::{
    close_account, transfer_checked, CloseAccount, Mint, Token, TokenAccount, TransferChecked,
};

use crate::{
    constants::*,
    error::MarketplaceError,
    state::{Listing, SellerProfile},
};

#[derive(Accounts)]
pub struct CancelListing<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        mut,
        seeds = [SELLER_SEED, seller_profile.owner.as_ref()],
        bump = seller_profile.bump,
        has_one = owner @ MarketplaceError::Unauthorized
    )]
    pub seller_profile: Account<'info, SellerProfile>,
    #[account(
        mut,
        close = owner,
        seeds = [
            LISTING_SEED,
            listing.seller_profile.as_ref(),
            listing.listing_id.to_le_bytes().as_ref()
        ],
        bump = listing.bump,
        constraint = listing.seller_profile == seller_profile.key()
            @ MarketplaceError::ListingProfileMismatch,
        has_one = nft_mint @ MarketplaceError::InvalidNft
    )]
    pub listing: Account<'info, Listing>,
    pub nft_mint: Account<'info, Mint>,
    #[account(
        mut,
        associated_token::mint = nft_mint,
        associated_token::authority = listing
    )]
    pub vault: Account<'info, TokenAccount>,
    #[account(
        mut,
        token::mint = nft_mint,
        token::authority = owner
    )]
    pub owner_token_account: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

pub fn handle_cancel_listing(ctx: Context<CancelListing>) -> Result<()> {
    let profile_key = ctx.accounts.listing.seller_profile;
    let id_bytes = ctx.accounts.listing.listing_id.to_le_bytes();
    let bump = [ctx.accounts.listing.bump];
    let seeds: &[&[u8]] = &[LISTING_SEED, profile_key.as_ref(), &id_bytes, &bump];
    let signer = &[seeds];

    transfer_checked(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.key(),
            TransferChecked {
                from: ctx.accounts.vault.to_account_info(),
                mint: ctx.accounts.nft_mint.to_account_info(),
                to: ctx.accounts.owner_token_account.to_account_info(),
                authority: ctx.accounts.listing.to_account_info(),
            },
            signer,
        ),
        1,
        0,
    )?;
    close_account(CpiContext::new_with_signer(
        ctx.accounts.token_program.key(),
        CloseAccount {
            account: ctx.accounts.vault.to_account_info(),
            destination: ctx.accounts.owner.to_account_info(),
            authority: ctx.accounts.listing.to_account_info(),
        },
        signer,
    ))?;

    let profile = &mut ctx.accounts.seller_profile;
    profile.active_listings = profile
        .active_listings
        .checked_sub(1)
        .ok_or(MarketplaceError::Overflow)?;
    Ok(())
}