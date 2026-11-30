import * as anchor from "@anchor-lang/core";
import { Program, BN } from "@anchor-lang/core";
import { Connection, Keypair, PublicKey, SystemProgram } from "@solana/web3.js";
import {
  createMint, getOrCreateAssociatedTokenAccount, mintTo,
  getAssociatedTokenAddressSync, TOKEN_PROGRAM_ID, ASSOCIATED_TOKEN_PROGRAM_ID,
} from "@solana/spl-token";
import fs from "fs";
import os from "os";
import path from "path";

const MAX_ACTIVE = 2;
const conn = new Connection(process.env.RPC_URL ?? "https://api.devnet.solana.com", "confirmed");
const payer = Keypair.fromSecretKey(
  Uint8Array.from(JSON.parse(fs.readFileSync(path.join(os.homedir(), ".config/solana/id.json"), "utf8")))
);
const idl = JSON.parse(fs.readFileSync(path.resolve("../app/src/idl/nft_marketplace.json"), "utf8"));
const provider = new anchor.AnchorProvider(conn, new anchor.Wallet(payer), { commitment: "confirmed" });
const program = new Program(idl, provider) as any;
const pid = new PublicKey(idl.address);

const [marketplace] = PublicKey.findProgramAddressSync([Buffer.from("marketplace")], pid);
const profilePda = (o: PublicKey) =>
  PublicKey.findProgramAddressSync([Buffer.from("seller"), o.toBuffer()], pid)[0];
const listingPda = (p: PublicKey, id: BN) =>
  PublicKey.findProgramAddressSync([Buffer.from("listing"), p.toBuffer(), id.toArrayLike(Buffer, "le", 8)], pid)[0];
const ata = (mint: PublicKey, owner: PublicKey) => getAssociatedTokenAddressSync(mint, owner, true);
const link = (s: string) => `https://explorer.solana.com/tx/${s}?cluster=devnet`;

type Row = { caso: string; op: string; esperado: string; observado: string; evidencia: string };
const rows: Row[] = [];

async function fund(to: PublicKey, sol: number) {
  const tx = new anchor.web3.Transaction().add(
    SystemProgram.transfer({ fromPubkey: payer.publicKey, toPubkey: to, lamports: Math.round(sol * 1e9) })
  );
  await provider.sendAndConfirm(tx);
}

async function newNft(owner: PublicKey): Promise<PublicKey> {
  const mint = await createMint(conn, payer, payer.publicKey, null, 0);
  const acc = await getOrCreateAssociatedTokenAccount(conn, payer, mint, owner);
  await mintTo(conn, payer, mint, acc.address, payer, 1);
  return mint;
}

async function tokenAmount(account: PublicKey): Promise<string> {
  try { return (await conn.getTokenAccountBalance(account)).value.amount; } catch { return "cuenta no existe"; }
}

async function exists(k: PublicKey) { return (await conn.getAccountInfo(k)) !== null; }

async function ok(caso: string, op: string, esperado: string, fn: () => Promise<string>, check: () => Promise<string>) {
  const sig = await fn();
  const observado = await check();
  rows.push({ caso, op, esperado, observado, evidencia: `[${sig.slice(0, 12)}…](${link(sig)})` });
  console.log("OK   ", caso, op);
}

async function rejected(caso: string, op: string, code: string, fn: () => Promise<string>, check: () => Promise<string>) {
  let got = "NO FALLÓ";
  try { await fn(); } catch (e: any) { got = e?.error?.errorCode?.code ?? String(e?.message ?? e).slice(0, 120); }
  const observado = await check();
  const pass = got === code || (code === "*" && got !== "NO FALLÓ");
  rows.push({ caso, op, esperado: `rechazo ${code}`, observado: `error: ${got}; ${observado}`, evidencia: "error de simulación, sin firma" });
  console.log(pass ? "OK   " : "FALLA", caso, op, "->", got);
}

async function main() {
  const seller = Keypair.generate();
  const bob = Keypair.generate();
  const intruso = Keypair.generate();
  await fund(seller.publicKey, 0.3);
  await fund(bob.publicKey, 0.1);
  await fund(intruso.publicKey, 0.05);

  const sp = profilePda(seller.publicKey);
  const bp = profilePda(bob.publicKey);

  // ---- Caso 1: crear Marketplace y perfil ----
  if (!(await exists(marketplace))) {
    await program.methods.initializeMarketplace(new BN(MAX_ACTIVE))
      .accounts({ authority: payer.publicKey, marketplace, systemProgram: SystemProgram.programId }).rpc();
  }
  await ok("1", "create_seller_profile", "perfil existe, seller_id asignado",
    () => program.methods.createSellerProfile()
      .accounts({ owner: seller.publicKey, marketplace, sellerProfile: sp, systemProgram: SystemProgram.programId })
      .signers([seller]).rpc(),
    async () => { const p = await program.account.sellerProfile.fetch(sp); return `seller_id=${p.sellerId}, active=${p.activeListings}`; });

  const listAccounts = (owner: Keypair, mint: PublicKey, listing: PublicKey, profile: PublicKey) => ({
    owner: owner.publicKey, marketplace, sellerProfile: profile, nftMint: mint,
    ownerTokenAccount: ata(mint, owner.publicKey), listing, vault: ata(mint, listing),
    associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID, tokenProgram: TOKEN_PROGRAM_ID,
    systemProgram: SystemProgram.programId,
  });
  const nextId = async () => (await program.account.marketplace.fetch(marketplace)).nextListingId as BN;

  const mint1 = await newNft(seller.publicKey);
  const mint2 = await newNft(seller.publicKey);
  const mint3 = await newNft(seller.publicKey);

  // ---- Caso 2: crear listado ----
  const id1 = await nextId();
  const l1 = listingPda(sp, id1);
  await ok("2", "create_listing", "Listing creado, NFT en la bóveda, active_listings=1",
    () => program.methods.createListing(new BN(1_000_000)).accounts(listAccounts(seller, mint1, l1, sp)).signers([seller]).rpc(),
    async () => `vault=${await tokenAmount(ata(mint1, l1))}, active=${(await program.account.sellerProfile.fetch(sp)).activeListings}`);

  // ---- Caso 3: corregir importe ----
  await ok("3", "update_price", "cambia price, mismo seller_profile",
    () => program.methods.updatePrice(new BN(2_000_000)).accounts({ owner: seller.publicKey, sellerProfile: sp, listing: l1 }).signers([seller]).rpc(),
    async () => { const l = await program.account.listing.fetch(l1); return `price=${l.price}, profile ok=${l.sellerProfile.equals(sp)}`; });

  // ---- Caso 6: wallet no autorizada ----
  await rejected("6", "update_price por intruso", "Unauthorized",
    () => program.methods.updatePrice(new BN(5)).accounts({ owner: intruso.publicKey, sellerProfile: sp, listing: l1 }).signers([intruso]).rpc(),
    async () => `price sigue ${(await program.account.listing.fetch(l1)).price}`);
  await rejected("6", "cancel_listing por intruso", "Unauthorized",
    () => program.methods.cancelListing().accounts({
      owner: intruso.publicKey, sellerProfile: sp, listing: l1, nftMint: mint1, vault: ata(mint1, l1),
      ownerTokenAccount: ata(mint1, seller.publicKey), tokenProgram: TOKEN_PROGRAM_ID }).signers([intruso]).rpc(),
    async () => `bóveda sigue con ${await tokenAmount(ata(mint1, l1))}`);

  // ---- Caso 7: listado ajeno al perfil ----
  await program.methods.createSellerProfile()
    .accounts({ owner: bob.publicKey, marketplace, sellerProfile: bp, systemProgram: SystemProgram.programId })
    .signers([bob]).rpc();
  await rejected("7", "update_price con perfil ajeno", "ListingProfileMismatch",
    () => program.methods.updatePrice(new BN(5)).accounts({ owner: bob.publicKey, sellerProfile: bp, listing: l1 }).signers([bob]).rpc(),
    async () => `price sigue ${(await program.account.listing.fetch(l1)).price}`);

  // ---- Caso 8: baja con listados activos ----
  await rejected("8", "close_seller_profile con listados", "ProfileHasActiveListings",
    () => program.methods.closeSellerProfile().accounts({ owner: seller.publicKey, sellerProfile: sp }).signers([seller]).rpc(),
    async () => `perfil existe=${await exists(sp)}, active=${(await program.account.sellerProfile.fetch(sp)).activeListings}`);

  // ---- Caso 9: aporte propio (máximo de listados activos) ----
  const id2 = await nextId();
  const l2 = listingPda(sp, id2);
  await ok("9", "create_listing (2 de 2)", "se crea: queda justo en el máximo",
    () => program.methods.createListing(new BN(1_000_000)).accounts(listAccounts(seller, mint2, l2, sp)).signers([seller]).rpc(),
    async () => `active=${(await program.account.sellerProfile.fetch(sp)).activeListings}`);
  const id3 = await nextId();
  const l3 = listingPda(sp, id3);
  await rejected("9", "create_listing (3 de 2)", "MaxListingsReached",
    () => program.methods.createListing(new BN(1_000_000)).accounts(listAccounts(seller, mint3, l3, sp)).signers([seller]).rpc(),
    async () => `active=${(await program.account.sellerProfile.fetch(sp)).activeListings}, NFT sigue en la wallet=${await tokenAmount(ata(mint3, seller.publicKey))}`);

  // ---- Caso 4: devolución (cancelar) ----
  await ok("4", "cancel_listing", "Listing y bóveda cerrados, NFT devuelto, active baja",
    () => program.methods.cancelListing().accounts({
      owner: seller.publicKey, sellerProfile: sp, listing: l1, nftMint: mint1, vault: ata(mint1, l1),
      ownerTokenAccount: ata(mint1, seller.publicKey), tokenProgram: TOKEN_PROGRAM_ID }).signers([seller]).rpc(),
    async () => `listing existe=${await exists(l1)}, NFT en wallet=${await tokenAmount(ata(mint1, seller.publicKey))}, active=${(await program.account.sellerProfile.fetch(sp)).activeListings}`);
  await ok("9", "create_listing tras cancelar", "vuelve a poder listar",
    () => program.methods.createListing(new BN(1_000_000)).accounts(listAccounts(seller, mint3, l3, sp)).signers([seller]).rpc(),
    async () => `active=${(await program.account.sellerProfile.fetch(sp)).activeListings}`);

  // ---- Caso 5: baja de perfil vacío, el contador no retrocede ----
  const before = (await program.account.sellerProfile.fetch(bp)).sellerId;
  await ok("5", "close_seller_profile (vacío)", "perfil cerrado",
    () => program.methods.closeSellerProfile().accounts({ owner: bob.publicKey, sellerProfile: bp }).signers([bob]).rpc(),
    async () => `perfil existe=${await exists(bp)}`);
  await ok("5", "create_seller_profile (recrear)", `seller_id mayor que ${before}`,
    () => program.methods.createSellerProfile()
      .accounts({ owner: bob.publicKey, marketplace, sellerProfile: bp, systemProgram: SystemProgram.programId })
      .signers([bob]).rpc(),
    async () => `seller_id=${(await program.account.sellerProfile.fetch(bp)).sellerId}`);

  // ---- Informe ----
  const md = [
    "# Pruebas y evidencias (Devnet)", "",
    `Program ID: \`${pid.toBase58()}\``, `Fecha: ${new Date().toISOString()}`, "",
    "| Caso | Operación | Esperado | Observado | Evidencia |", "|---|---|---|---|---|",
    ...rows.map(r => `| ${r.caso} | ${r.op} | ${r.esperado} | ${r.observado} | ${r.evidencia} |`),
  ].join("\n");
  fs.writeFileSync(path.resolve("../docs/evidencias/evidencias.md"), md);
  console.log("\nInforme escrito en docs/evidencias/evidencias.md");
}

main().catch((e) => { console.error(e); process.exit(1); });