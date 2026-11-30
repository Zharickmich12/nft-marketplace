# NFT Marketplace en Solana

**Proyecto final Advanced, bootcamp Solana de WayLearn.**
Ruta elegida: **Proyecto propio**.
Autora: Zharick Michelle Fetecua Huertas.

## Propósito
Un vendedor crea su perfil y lista NFTs a un precio en SOL. El NFT queda en
custodia en una bóveda controlada por el programa. El vendedor puede cambiar
el precio, cancelar el listado o cerrar su perfil, y esto último solo si no
tiene listados activos. Cada vendedor tiene un máximo de listados activos.

## Despliegue
- Red: Devnet
- Program ID: `9YhqwzbhzNwYHF3TRK99HJgYJFiDPEJ6R3wufuSNUFVZ`
- Explorer: [Ver programa en Solana Explorer (Devnet)](https://explorer.solana.com/address/9YhqwzbhzNwYHF3TRK99HJgYJFiDPEJ6R3wufuSNUFVZ?cluster=devnet)

## Estructura
- `contracts/`: programa Anchor y tests
- `app/`: frontend con wallet
- `docs/evidencias/`: pruebas y evidencias

## Arquitectura
| Cuenta | Seeds | Campos |
|---|---|---|
| `Marketplace` | `["marketplace"]` | authority, next_seller_id, next_listing_id, max_active_listings, bump |
| `SellerProfile` | `["seller", owner]` | owner, seller_id, active_listings, total_listings, bump |
| `Listing` | `["listing", seller_profile, listing_id]` | seller_profile, owner, nft_mint, listing_id, price, created_at, bump |

Bóveda: token account del NFT cuya autoridad es la PDA `Listing`.

| Instrucción | Firma | Qué hace |
|---|---|---|
| `initialize_marketplace` | authority | crea la configuración y los contadores |
| `create_seller_profile` | owner | crea el perfil con un `seller_id` nuevo |
| `create_listing` | owner | crea el listado y deposita el NFT en la bóveda |
| `update_price` | owner | cambia el precio de su listado |
| `cancel_listing` | owner | devuelve el NFT y cierra bóveda y listado |
| `close_seller_profile` | owner | cierra el perfil solo si no tiene listados activos |

## Configuración y ejecución
Requisitos: Rust, Solana CLI, Anchor 1.1.2, Node (se usó WSL2).
[PENDIENTE: comandos de build, test, deploy y frontend]

## Pruebas y evidencias
Tabla de casos, resultados y firmas en `docs/evidencias/`. [PENDIENTE]

## Aporte propio
Regla de negocio: máximo de listados activos por vendedor
(`max_active_listings`, guardado en `Marketplace`).
- Válido: con el máximo menos uno, se puede crear otro listado.
- Rechazo: al llegar al máximo, `create_listing` falla con `MaxListingsReached`.
- Tras cancelar un listado, el vendedor puede volver a listar.
Por qué: evita que un solo vendedor sature el marketplace.

## Qué reutilicé
Plantilla de `anchor init`, librerías de Anchor y SPL Token. Apoyo de IA para
planear y revisar; el código lo revisé y probé yo. [PENDIENTE: ajustar]

## Correspondencia con Pruebas y evidencias
[PENDIENTE: tabla de los 8 casos + aporte]