use {
    anchor_lang::{
        prelude::Pubkey,
        solana_program::{
            instruction::{AccountMeta, Instruction},
            system_program,
        },
        AccountDeserialize, InstructionData, ToAccountMetas,
    },
    anchor_spl::{associated_token, token},
    litesvm::LiteSVM,
    nft_marketplace::state::{Listing, Marketplace, SellerProfile},
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
};

const PRICE: u64 = 1_000_000;

const E_INVALID_PRICE: &str = "Custom(6000)";
const E_UNAUTHORIZED: &str = "Custom(6001)";
const E_HAS_ACTIVE: &str = "Custom(6002)";
const E_MISMATCH: &str = "Custom(6003)";
const E_MAX_LISTINGS: &str = "Custom(6004)";

fn send(
    svm: &mut LiteSVM,
    ixs: &[Instruction],
    payer: &Keypair,
    extra: &[&Keypair],
) -> Result<(), String> {
    svm.expire_blockhash();
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(ixs, Some(&payer.pubkey()), &blockhash);
    let mut signers: Vec<&dyn Signer> = vec![payer as &dyn Signer];
    for k in extra {
        signers.push(*k as &dyn Signer);
    }
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &signers).unwrap();
    svm.send_transaction(tx)
        .map(|_| ())
        .map_err(|e| format!("{:?}", e.err))
}

fn ata(wallet: &Pubkey, mint: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(
        &[wallet.as_ref(), token::ID.as_ref(), mint.as_ref()],
        &associated_token::ID,
    )
    .0
}

fn create_account_ix(
    from: &Pubkey,
    to: &Pubkey,
    lamports: u64,
    space: u64,
    owner: &Pubkey,
) -> Instruction {
    let mut data = vec![];
    data.extend_from_slice(&0u32.to_le_bytes());
    data.extend_from_slice(&lamports.to_le_bytes());
    data.extend_from_slice(&space.to_le_bytes());
    data.extend_from_slice(owner.as_ref());
    Instruction::new_with_bytes(
        system_program::ID,
        &data,
        vec![AccountMeta::new(*from, true), AccountMeta::new(*to, true)],
    )
}

fn init_mint_ix(mint: &Pubkey, authority: &Pubkey) -> Instruction {
    let mut data = vec![20u8, 0u8];
    data.extend_from_slice(authority.as_ref());
    data.push(0);
    Instruction::new_with_bytes(token::ID, &data, vec![AccountMeta::new(*mint, false)])
}

fn create_ata_ix(payer: &Pubkey, wallet: &Pubkey, mint: &Pubkey) -> Instruction {
    Instruction::new_with_bytes(
        associated_token::ID,
        &[0u8],
        vec![
            AccountMeta::new(*payer, true),
            AccountMeta::new(ata(wallet, mint), false),
            AccountMeta::new_readonly(*wallet, false),
            AccountMeta::new_readonly(*mint, false),
            AccountMeta::new_readonly(system_program::ID, false),
            AccountMeta::new_readonly(token::ID, false),
        ],
    )
}

fn mint_to_ix(mint: &Pubkey, dest: &Pubkey, authority: &Pubkey, amount: u64) -> Instruction {
    let mut data = vec![7u8];
    data.extend_from_slice(&amount.to_le_bytes());
    Instruction::new_with_bytes(
        token::ID,
        &data,
        vec![
            AccountMeta::new(*mint, false),
            AccountMeta::new(*dest, false),
            AccountMeta::new_readonly(*authority, true),
        ],
    )
}

// ---------- entorno de prueba ----------

struct Env {
    svm: LiteSVM,
    program_id: Pubkey,
    marketplace: Pubkey,
}

impl Env {
    fn new(max_active_listings: u64) -> Self {
        let program_id = nft_marketplace::id();
        let marketplace = Pubkey::find_program_address(
            &[nft_marketplace::constants::MARKETPLACE_SEED],
            &program_id,
        )
        .0;
        let mut svm = LiteSVM::new();
        let bytes = include_bytes!(concat!(
            env!("CARGO_TARGET_TMPDIR"),
            "/../deploy/nft_marketplace.so"
        ));
        svm.add_program(program_id, bytes).unwrap();

        let authority = Keypair::new();
        svm.airdrop(&authority.pubkey(), 1_000_000_000).unwrap();
        let ix = Instruction::new_with_bytes(
            program_id,
            &nft_marketplace::instruction::InitializeMarketplace { max_active_listings }.data(),
            nft_marketplace::accounts::InitializeMarketplace {
                authority: authority.pubkey(),
                marketplace,
                system_program: system_program::ID,
            }
            .to_account_metas(None),
        );
        send(&mut svm, &[ix], &authority, &[]).unwrap();

        Env { svm, program_id, marketplace }
    }

    fn user(&mut self) -> Keypair {
        let k = Keypair::new();
        self.svm.airdrop(&k.pubkey(), 5_000_000_000).unwrap();
        k
    }

    fn profile_of(&self, owner: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(
            &[nft_marketplace::constants::SELLER_SEED, owner.as_ref()],
            &self.program_id,
        )
        .0
    }

    fn listing_pda(&self, profile: &Pubkey, id: u64) -> Pubkey {
        Pubkey::find_program_address(
            &[
                nft_marketplace::constants::LISTING_SEED,
                profile.as_ref(),
                &id.to_le_bytes(),
            ],
            &self.program_id,
        )
        .0
    }

    fn read<T: AccountDeserialize>(&self, key: &Pubkey) -> T {
        let acc = self.svm.get_account(key).unwrap();
        let mut data: &[u8] = &acc.data;
        T::try_deserialize(&mut data).unwrap()
    }

    fn exists(&self, key: &Pubkey) -> bool {
        self.svm.get_account(key).map_or(false, |a| a.lamports > 0)
    }

    fn amount(&self, token_account: &Pubkey) -> u64 {
        self.svm.get_account(token_account).map_or(0, |a| {
            if a.data.len() >= 72 {
                u64::from_le_bytes(a.data[64..72].try_into().unwrap())
            } else {
                0
            }
        })
    }

    fn next_listing_id(&self) -> u64 {
        self.read::<Marketplace>(&self.marketplace).next_listing_id
    }

    fn create_profile(&mut self, owner: &Keypair) -> Result<(), String> {
        let ix = Instruction::new_with_bytes(
            self.program_id,
            &nft_marketplace::instruction::CreateSellerProfile {}.data(),
            nft_marketplace::accounts::CreateSellerProfile {
                owner: owner.pubkey(),
                marketplace: self.marketplace,
                seller_profile: self.profile_of(&owner.pubkey()),
                system_program: system_program::ID,
            }
            .to_account_metas(None),
        );
        send(&mut self.svm, &[ix], owner, &[])
    }

    fn create_nft(&mut self, owner: &Keypair) -> Pubkey {
        let mint = Keypair::new();
        let rent = self.svm.minimum_balance_for_rent_exemption(82);
        let dest = ata(&owner.pubkey(), &mint.pubkey());
        let ixs = [
            create_account_ix(&owner.pubkey(), &mint.pubkey(), rent, 82, &token::ID),
            init_mint_ix(&mint.pubkey(), &owner.pubkey()),
            create_ata_ix(&owner.pubkey(), &owner.pubkey(), &mint.pubkey()),
            mint_to_ix(&mint.pubkey(), &dest, &owner.pubkey(), 1),
        ];
        send(&mut self.svm, &ixs, owner, &[&mint]).unwrap();
        mint.pubkey()
    }

    fn create_listing_with(
        &mut self,
        owner: &Keypair,
        mint: Pubkey,
        price: u64,
        token_account: Pubkey,
    ) -> Result<Pubkey, String> {
        let profile = self.profile_of(&owner.pubkey());
        let listing = self.listing_pda(&profile, self.next_listing_id());
        let ix = Instruction::new_with_bytes(
            self.program_id,
            &nft_marketplace::instruction::CreateListing { price }.data(),
            nft_marketplace::accounts::CreateListing {
                owner: owner.pubkey(),
                marketplace: self.marketplace,
                seller_profile: profile,
                nft_mint: mint,
                owner_token_account: token_account,
                listing,
                vault: ata(&listing, &mint),
                associated_token_program: associated_token::ID,
                token_program: token::ID,
                system_program: system_program::ID,
            }
            .to_account_metas(None),
        );
        send(&mut self.svm, &[ix], owner, &[]).map(|_| listing)
    }

    fn create_listing(&mut self, owner: &Keypair, mint: Pubkey, price: u64) -> Result<Pubkey, String> {
        let token_account = ata(&owner.pubkey(), &mint);
        self.create_listing_with(owner, mint, price, token_account)
    }

    fn update_price(
        &mut self,
        signer: &Keypair,
        profile: Pubkey,
        listing: Pubkey,
        new_price: u64,
    ) -> Result<(), String> {
        let ix = Instruction::new_with_bytes(
            self.program_id,
            &nft_marketplace::instruction::UpdatePrice { new_price }.data(),
            nft_marketplace::accounts::UpdatePrice {
                owner: signer.pubkey(),
                seller_profile: profile,
                listing,
            }
            .to_account_metas(None),
        );
        send(&mut self.svm, &[ix], signer, &[])
    }

    fn cancel(
        &mut self,
        signer: &Keypair,
        profile: Pubkey,
        listing: Pubkey,
        mint: Pubkey,
        destination: Pubkey,
    ) -> Result<(), String> {
        let ix = Instruction::new_with_bytes(
            self.program_id,
            &nft_marketplace::instruction::CancelListing {}.data(),
            nft_marketplace::accounts::CancelListing {
                owner: signer.pubkey(),
                seller_profile: profile,
                listing,
                nft_mint: mint,
                vault: ata(&listing, &mint),
                owner_token_account: destination,
                token_program: token::ID,
            }
            .to_account_metas(None),
        );
        send(&mut self.svm, &[ix], signer, &[])
    }

    fn close_profile(&mut self, signer: &Keypair, profile: Pubkey) -> Result<(), String> {
        let ix = Instruction::new_with_bytes(
            self.program_id,
            &nft_marketplace::instruction::CloseSellerProfile {}.data(),
            nft_marketplace::accounts::CloseSellerProfile {
                owner: signer.pubkey(),
                seller_profile: profile,
            }
            .to_account_metas(None),
        );
        send(&mut self.svm, &[ix], signer, &[])
    }
}

// ---------- caso 2: crear listado ----------

#[test]
fn create_listing_ok() {
    let mut env = Env::new(3);
    let alice = env.user();
    env.create_profile(&alice).unwrap();
    let mint = env.create_nft(&alice);
    let alice_ata = ata(&alice.pubkey(), &mint);
    assert_eq!(env.amount(&alice_ata), 1);

    let listing = env.create_listing(&alice, mint, PRICE).unwrap();

    assert_eq!(env.amount(&alice_ata), 0);
    assert_eq!(env.amount(&ata(&listing, &mint)), 1);

    let l = env.read::<Listing>(&listing);
    let profile = env.profile_of(&alice.pubkey());
    assert_eq!(l.price, PRICE);
    assert_eq!(l.owner, alice.pubkey());
    assert_eq!(l.seller_profile, profile);
    assert_eq!(l.nft_mint, mint);

    let p = env.read::<SellerProfile>(&profile);
    assert_eq!(p.active_listings, 1);
    assert_eq!(p.total_listings, 1);
    assert_eq!(env.next_listing_id(), 2);
}

#[test]
fn create_listing_rejects_zero_price() {
    let mut env = Env::new(3);
    let alice = env.user();
    env.create_profile(&alice).unwrap();
    let mint = env.create_nft(&alice);

    let err = env.create_listing(&alice, mint, 0).unwrap_err();
    assert!(err.contains(E_INVALID_PRICE), "error inesperado: {err}");

    assert_eq!(env.amount(&ata(&alice.pubkey(), &mint)), 1);
    let p = env.read::<SellerProfile>(&env.profile_of(&alice.pubkey()));
    assert_eq!(p.active_listings, 0);
    assert_eq!(env.next_listing_id(), 1);
}

#[test]
fn create_listing_rejects_foreign_nft() {
    let mut env = Env::new(3);
    let alice = env.user();
    let mallory = env.user();
    env.create_profile(&alice).unwrap();
    env.create_profile(&mallory).unwrap();
    let mint = env.create_nft(&alice);
    let alice_ata = ata(&alice.pubkey(), &mint);

    let res = env.create_listing_with(&mallory, mint, PRICE, alice_ata);
    assert!(res.is_err());

    assert_eq!(env.amount(&alice_ata), 1);
    let p = env.read::<SellerProfile>(&env.profile_of(&mallory.pubkey()));
    assert_eq!(p.active_listings, 0);
}

// ---------- caso 3: corregir importe ----------

#[test]
fn update_price_ok() {
    let mut env = Env::new(3);
    let alice = env.user();
    env.create_profile(&alice).unwrap();
    let mint = env.create_nft(&alice);
    let listing = env.create_listing(&alice, mint, PRICE).unwrap();
    let profile = env.profile_of(&alice.pubkey());

    env.update_price(&alice, profile, listing, 2 * PRICE).unwrap();

    let l = env.read::<Listing>(&listing);
    assert_eq!(l.price, 2 * PRICE);
    assert_eq!(l.seller_profile, profile);
    assert_eq!(l.nft_mint, mint);
}

// ---------- caso 6: wallet no autorizada ----------

#[test]
fn update_price_rejects_unauthorized_wallet() {
    let mut env = Env::new(3);
    let alice = env.user();
    let intruso = env.user();
    env.create_profile(&alice).unwrap();
    let mint = env.create_nft(&alice);
    let listing = env.create_listing(&alice, mint, PRICE).unwrap();
    let profile = env.profile_of(&alice.pubkey());

    let err = env.update_price(&intruso, profile, listing, 5).unwrap_err();
    assert!(err.contains(E_UNAUTHORIZED), "error inesperado: {err}");
    assert_eq!(env.read::<Listing>(&listing).price, PRICE);
}

#[test]
fn cancel_listing_rejects_unauthorized_wallet() {
    let mut env = Env::new(3);
    let alice = env.user();
    let intruso = env.user();
    env.create_profile(&alice).unwrap();
    let mint = env.create_nft(&alice);
    let listing = env.create_listing(&alice, mint, PRICE).unwrap();
    let profile = env.profile_of(&alice.pubkey());

    let alice_ata = ata(&alice.pubkey(), &mint);
    let err = env
        .cancel(&intruso, profile, listing, mint, alice_ata)
        .unwrap_err();
    assert!(err.contains(E_UNAUTHORIZED), "error inesperado: {err}");

    assert!(env.exists(&listing));
    assert_eq!(env.amount(&ata(&listing, &mint)), 1);
    assert_eq!(env.read::<SellerProfile>(&profile).active_listings, 1);
}

// ---------- caso 7: listado ajeno al perfil ----------

#[test]
fn update_price_rejects_listing_of_another_profile() {
    let mut env = Env::new(3);
    let alice = env.user();
    let bob = env.user();
    env.create_profile(&alice).unwrap();
    env.create_profile(&bob).unwrap();
    let mint = env.create_nft(&alice);
    let listing = env.create_listing(&alice, mint, PRICE).unwrap();

    let bob_profile = env.profile_of(&bob.pubkey());
    let err = env.update_price(&bob, bob_profile, listing, 5).unwrap_err();
    assert!(err.contains(E_MISMATCH), "error inesperado: {err}");
    assert_eq!(env.read::<Listing>(&listing).price, PRICE);
}

// ---------- caso 4: devolución (cancelar) ----------

#[test]
fn cancel_listing_ok() {
    let mut env = Env::new(3);
    let alice = env.user();
    env.create_profile(&alice).unwrap();
    let mint = env.create_nft(&alice);
    let alice_ata = ata(&alice.pubkey(), &mint);
    let listing = env.create_listing(&alice, mint, PRICE).unwrap();
    let profile = env.profile_of(&alice.pubkey());

    env.cancel(&alice, profile, listing, mint, alice_ata).unwrap();

    assert_eq!(env.amount(&alice_ata), 1);
    assert!(!env.exists(&listing));
    assert!(!env.exists(&ata(&listing, &mint)));
    let p = env.read::<SellerProfile>(&profile);
    assert_eq!(p.active_listings, 0);
    assert_eq!(p.total_listings, 1);
}

// ---------- caso 5: baja de perfil vacío ----------

#[test]
fn close_empty_profile_and_ids_do_not_go_back() {
    let mut env = Env::new(3);
    let alice = env.user();
    env.create_profile(&alice).unwrap();
    let profile = env.profile_of(&alice.pubkey());
    assert_eq!(env.read::<SellerProfile>(&profile).seller_id, 1);

    env.close_profile(&alice, profile).unwrap();
    assert!(!env.exists(&profile));

    env.create_profile(&alice).unwrap();
    assert_eq!(env.read::<SellerProfile>(&profile).seller_id, 2);
    assert_eq!(env.read::<Marketplace>(&env.marketplace).next_seller_id, 3);
}

// ---------- caso 8: baja con listados activos ----------

#[test]
fn close_profile_rejects_active_listings() {
    let mut env = Env::new(3);
    let alice = env.user();
    env.create_profile(&alice).unwrap();
    let mint = env.create_nft(&alice);
    let listing = env.create_listing(&alice, mint, PRICE).unwrap();
    let profile = env.profile_of(&alice.pubkey());

    let err = env.close_profile(&alice, profile).unwrap_err();
    assert!(err.contains(E_HAS_ACTIVE), "error inesperado: {err}");

    assert!(env.exists(&profile));
    assert!(env.exists(&listing));
    assert_eq!(env.read::<SellerProfile>(&profile).active_listings, 1);
}

// ---------- caso 9: aporte propio, máximo de listados activos ----------

#[test]
fn max_active_listings_rule() {
    let mut env = Env::new(2);
    let alice = env.user();
    env.create_profile(&alice).unwrap();
    let profile = env.profile_of(&alice.pubkey());
    let m1 = env.create_nft(&alice);
    let m2 = env.create_nft(&alice);
    let m3 = env.create_nft(&alice);

    let l1 = env.create_listing(&alice, m1, PRICE).unwrap();
    env.create_listing(&alice, m2, PRICE).unwrap();

    let err = env.create_listing(&alice, m3, PRICE).unwrap_err();
    assert!(err.contains(E_MAX_LISTINGS), "error inesperado: {err}");
    assert_eq!(env.read::<SellerProfile>(&profile).active_listings, 2);
    assert_eq!(env.amount(&ata(&alice.pubkey(), &m3)), 1);

    env.cancel(&alice, profile, l1, m1, ata(&alice.pubkey(), &m1)).unwrap();
    env.create_listing(&alice, m3, PRICE).unwrap();
    assert_eq!(env.read::<SellerProfile>(&profile).active_listings, 2);
}