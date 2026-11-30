use anchor_lang::prelude::*;

#[error_code]
pub enum MarketplaceError {
    #[msg("The price must be greater than zero")]
    InvalidPrice,
    #[msg("The signer is not authorized for this operation")]
    Unauthorized,
    #[msg("The seller profile still has active listings")]
    ProfileHasActiveListings,
    #[msg("The listing does not belong to this seller profile")]
    ListingProfileMismatch,
    #[msg("The seller reached the maximum of active listings")]
    MaxListingsReached,
    #[msg("The NFT is not valid for listing")]
    InvalidNft,
    #[msg("max_active_listings must be greater than zero")]
    InvalidMaxListings,
    #[msg("Arithmetic overflow")]
    Overflow,
}