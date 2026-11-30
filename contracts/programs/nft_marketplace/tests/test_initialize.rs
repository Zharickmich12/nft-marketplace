use {
    anchor_lang::{
        prelude::Pubkey,
        solana_program::{instruction::Instruction, system_program},
        AccountDeserialize, InstructionData, ToAccountMetas,
    },
    litesvm::LiteSVM,
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
};

fn setup() -> (LiteSVM, Pubkey, Keypair, Pubkey) {
    let program_id = nft_marketplace::id();
    let authority = Keypair::new();
    let marketplace =
        Pubkey::find_program_address(&[nft_marketplace::constants::MARKETPLACE_SEED], &program_id).0;

    let mut svm = LiteSVM::new();
    let bytes = include_bytes!(concat!(
        env!("CARGO_TARGET_TMPDIR"),
        "/../deploy/nft_marketplace.so"
    ));
    svm.add_program(program_id, bytes).unwrap();
    svm.airdrop(&authority.pubkey(), 1_000_000_000).unwrap();

    (svm, program_id, authority, marketplace)
}

fn send_initialize(
    svm: &mut LiteSVM,
    program_id: Pubkey,
    authority: &Keypair,
    marketplace: Pubkey,
    max_active_listings: u64,
) -> Result<(), String> {
    let instruction = Instruction::new_with_bytes(
        program_id,
        &nft_marketplace::instruction::InitializeMarketplace { max_active_listings }.data(),
        nft_marketplace::accounts::InitializeMarketplace {
            authority: authority.pubkey(),
            marketplace,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );

    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[instruction], Some(&authority.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[authority]).unwrap();

    svm.send_transaction(tx)
        .map(|_| ())
        .map_err(|e| format!("{:?}", e.err))
}

#[test]
fn initialize_marketplace_ok() {
    let (mut svm, program_id, authority, marketplace) = setup();

    let res = send_initialize(&mut svm, program_id, &authority, marketplace, 3);
    assert!(res.is_ok());

    let account = svm.get_account(&marketplace).unwrap();
    let mut data: &[u8] = &account.data;
    let state = nft_marketplace::state::Marketplace::try_deserialize(&mut data).unwrap();
    assert_eq!(state.authority, authority.pubkey());
    assert_eq!(state.next_seller_id, 1);
    assert_eq!(state.next_listing_id, 1);
    assert_eq!(state.max_active_listings, 3);
}

#[test]
fn initialize_marketplace_rejects_zero_max() {
    let (mut svm, program_id, authority, marketplace) = setup();

    let res = send_initialize(&mut svm, program_id, &authority, marketplace, 0);

    let err = res.unwrap_err();
    assert!(err.contains("Custom(6006)"), "error inesperado: {err}");

    assert!(svm.get_account(&marketplace).is_none());
}

fn send_create_profile(
    svm: &mut LiteSVM,
    program_id: Pubkey,
    owner: &Keypair,
    marketplace: Pubkey,
) -> Result<(), String> {
    let seller_profile = Pubkey::find_program_address(
        &[nft_marketplace::constants::SELLER_SEED, owner.pubkey().as_ref()],
        &program_id,
    )
    .0;

    let instruction = Instruction::new_with_bytes(
        program_id,
        &nft_marketplace::instruction::CreateSellerProfile {}.data(),
        nft_marketplace::accounts::CreateSellerProfile {
            owner: owner.pubkey(),
            marketplace,
            seller_profile,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );

    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[instruction], Some(&owner.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[owner]).unwrap();

    svm.send_transaction(tx)
        .map(|_| ())
        .map_err(|e| format!("{:?}", e.err))
}

#[test]
fn create_seller_profile_ok() {
    let (mut svm, program_id, authority, marketplace) = setup();
    send_initialize(&mut svm, program_id, &authority, marketplace, 3).unwrap();

    let owner = Keypair::new();
    svm.airdrop(&owner.pubkey(), 1_000_000_000).unwrap();
    send_create_profile(&mut svm, program_id, &owner, marketplace).unwrap();

    let profile_pda = Pubkey::find_program_address(
        &[nft_marketplace::constants::SELLER_SEED, owner.pubkey().as_ref()],
        &program_id,
    )
    .0;
    let account = svm.get_account(&profile_pda).unwrap();
    let mut data: &[u8] = &account.data;
    let profile = nft_marketplace::state::SellerProfile::try_deserialize(&mut data).unwrap();
    assert_eq!(profile.owner, owner.pubkey());
    assert_eq!(profile.seller_id, 1);
    assert_eq!(profile.active_listings, 0);
    assert_eq!(profile.total_listings, 0);

    let account = svm.get_account(&marketplace).unwrap();
    let mut data: &[u8] = &account.data;
    let state = nft_marketplace::state::Marketplace::try_deserialize(&mut data).unwrap();
    assert_eq!(state.next_seller_id, 2);
}

#[test]
fn create_seller_profile_rejects_duplicate() {
    let (mut svm, program_id, authority, marketplace) = setup();
    send_initialize(&mut svm, program_id, &authority, marketplace, 3).unwrap();

    let owner = Keypair::new();
    svm.airdrop(&owner.pubkey(), 1_000_000_000).unwrap();
    send_create_profile(&mut svm, program_id, &owner, marketplace).unwrap();

    svm.expire_blockhash();
    let res = send_create_profile(&mut svm, program_id, &owner, marketplace);
    assert!(res.is_err());

    let account = svm.get_account(&marketplace).unwrap();
    let mut data: &[u8] = &account.data;
    let state = nft_marketplace::state::Marketplace::try_deserialize(&mut data).unwrap();
    assert_eq!(state.next_seller_id, 2);
}