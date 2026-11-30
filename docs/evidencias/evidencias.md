# Pruebas y evidencias (Devnet)

Program ID: `9YhqwzbhzNwYHF3TRK99HJgYJFiDPEJ6R3wufuSNUFVZ`
Fecha: 2026-11-30T04:24:48.475Z

| Caso | Operación | Esperado | Observado | Evidencia |
|---|---|---|---|---|
| 1 | create_seller_profile | perfil existe, seller_id asignado | seller_id=1, active=0 | [62zTnXXiH1Ue…](https://explorer.solana.com/tx/62zTnXXiH1Ue9JRvm6u2Vwgi3bBHXjudqLmU61RnDefQNmFVaUrNEQco13MXjMDwRT67p2oYjhTxc4uKFVeJPUCZ?cluster=devnet) |
| 2 | create_listing | Listing creado, NFT en la bóveda, active_listings=1 | vault=1, active=1 | [4vxCGsnm9C8t…](https://explorer.solana.com/tx/4vxCGsnm9C8tBE5SL9JgiUUhYpYebrdeEuwFmjBrvUgaVxEYkMzQnJV3cEpKjwUBvfmdJYxmoKTwnTUVAX4VVwZu?cluster=devnet) |
| 3 | update_price | cambia price, mismo seller_profile | price=2000000, profile ok=true | [48yMk8HPEJJv…](https://explorer.solana.com/tx/48yMk8HPEJJvZk4LYy5R93U1dPvWfibeKvxAWxLiWVF1mS14tpyr1RJcrxg9fH8pxNXgmYkFgh1NEELodMVVjgpG?cluster=devnet) |
| 6 | update_price por intruso | rechazo Unauthorized | error: Unauthorized; price sigue 2000000 | error de simulación, sin firma |
| 6 | cancel_listing por intruso | rechazo Unauthorized | error: Unauthorized; bóveda sigue con 1 | error de simulación, sin firma |
| 7 | update_price con perfil ajeno | rechazo ListingProfileMismatch | error: ListingProfileMismatch; price sigue 2000000 | error de simulación, sin firma |
| 8 | close_seller_profile con listados | rechazo ProfileHasActiveListings | error: ProfileHasActiveListings; perfil existe=true, active=1 | error de simulación, sin firma |
| 9 | create_listing (2 de 2) | se crea: queda justo en el máximo | active=2 | [jrEHf3J5u1LS…](https://explorer.solana.com/tx/jrEHf3J5u1LSZ6oB7U7bx4EpRGpEYC3dRGVUW3Q71NjXSNmJr4Uyr66Z5n1JdRkoQFytEFTinCoQbGPzmpWKka8?cluster=devnet) |
| 9 | create_listing (3 de 2) | rechazo MaxListingsReached | error: MaxListingsReached; active=2, NFT sigue en la wallet=1 | error de simulación, sin firma |
| 4 | cancel_listing | Listing y bóveda cerrados, NFT devuelto, active baja | listing existe=false, NFT en wallet=1, active=1 | [sXsHnuHUk3iU…](https://explorer.solana.com/tx/sXsHnuHUk3iUkgHEdTwHJhZgCcihfnKiefzDr5ySv3zohoHnn6UMzz7QqNKazDKnyCh57t8Px7QC1spF7YevohC?cluster=devnet) |
| 9 | create_listing tras cancelar | vuelve a poder listar | active=2 | [4QN4hRN2eBcZ…](https://explorer.solana.com/tx/4QN4hRN2eBcZqYdXhYMyy4uBcySKFgTuFYmTcL1bdRJeLPF5atAjJNDVe7aiWqSgxWZBTfCvMcRWdkxFGB78M3e9?cluster=devnet) |
| 5 | close_seller_profile (vacío) | perfil cerrado | perfil existe=false | [2BTRNsHiikk1…](https://explorer.solana.com/tx/2BTRNsHiikk1dVSa2So7PwiaEtcURKjBioYk1CRLo9yLR94TTGPPf7Gs9vPqgnTQZxvS9orznmHsQtt3wBVjRKAR?cluster=devnet) |
| 5 | create_seller_profile (recrear) | seller_id mayor que 2 | seller_id=3 | [2cwVXG4pyXbJ…](https://explorer.solana.com/tx/2cwVXG4pyXbJwNuFHvT1FsfyER14hTYnSdFktwbqQY8aQY7CY3Yx8z4dzWibaHfcfu7R4cQVHL1ZNdX4At7Szcxp?cluster=devnet) |