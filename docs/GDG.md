# Blockfolk — Game Design Guide (GDG)

## Fully On-chain Multiplayer Sandbox

**Version:** 0.2.0 — Blockfolk naming and technical alignment  
**Date:** 15 December 2026  
**Status:** Pre-production / architecture validation  
**Game title:** Blockfolk  
**Working token ticker:** `$LOCK` (placeholder)  
**Platform:** Web browser (primary); native desktop via Bevy as a secondary target  
**Blockchain:** Solana + MagicBlock Ephemeral Rollups

> Build. Farm. Trade. Own your world.

Dokumen ini menjadi sumber acuan desain produk, game economy, dan scope development Blockfolk. Blockfolk terinspirasi dari mekanik sandbox sosial Growtopia, tetapi merupakan produk independen dengan aset, konten, dan identitas sendiri. Tidak ada ketergantungan pada server, kode, atau aset Growtopia.

**Document authority:** GDG menentukan perilaku produk dan requirement game; [TDD.md](./TDD.md) v0.1.0 menentukan technical implementation, Arctis architecture, dependency boundaries, protocol, security, dan validation gates. Ringkasan teknis di GDG bukan spesifikasi implementasi kedua. Jika detail teknis berbeda, gunakan TDD; perubahan perilaku produk atau biaya player harus disetujui pemilik project dan dicatat pada GDG.

**Revision 0.2.0:** nama Blockfolk ditetapkan oleh pemilik project. Referensi stack lama diselaraskan dengan TDD (Rust-first, Bevy, Pinocchio, MagicBlock, Arctis). Gameplay, ekonomi, ukuran world, dan batas kapasitas tidak berubah. Nama/ticker token tetap placeholder; clearance trademark, domain, dan branding publik belum selesai.

---

## Table of contents

1. [Product vision](#1-product-vision)
2. [Design decisions](#2-design-decisions)
3. [Core gameplay](#3-core-gameplay)
4. [Player and user experience](#4-player-and-user-experience)
5. [World system](#5-world-system)
6. [World lifecycle and persistence](#6-world-lifecycle-and-persistence)
7. [World Lock and ownership](#7-world-lock-and-ownership)
8. [Items, farming and crafting](#8-items-farming-and-crafting)
9. [Token and economic loop](#9-token-and-economic-loop)
10. [Monetization](#10-monetization)
11. [Player fees and cost model](#11-player-fees-and-cost-model)
12. [Technical architecture](#12-technical-architecture)
13. [On-chain account model](#13-on-chain-account-model)
14. [Multiplayer and concurrency](#14-multiplayer-and-concurrency)
15. [Program instructions and validation](#15-program-instructions-and-validation)
16. [Settlement and recovery](#16-settlement-and-recovery)
17. [Security and economic integrity](#17-security-and-economic-integrity)
18. [User interface](#18-user-interface)
19. [MVP scope and roadmap](#19-mvp-scope-and-roadmap)
20. [Testing and release gates](#20-testing-and-release-gates)
21. [Open decisions and risks](#21-open-decisions-and-risks)
22. [Technical references](#22-technical-references)

---

## 1. Product vision

Blockfolk adalah game sandbox 2D online di mana setiap player dapat memasuki world berdasarkan nama, bergerak bersama hingga 100 player, menghancurkan dan memasang block, farming, memproduksi barang, berdagang, serta memiliki world secara permanen melalui World Lock.

Game menggabungkan kebebasan membangun, interaksi sosial, dan player-driven economy. World dan item yang dibuat player merupakan konten utama, sehingga developer tidak harus terus-menerus membuat map, quest, atau level baru.

### 1.1 Target audience

- Web3 users yang telah memiliki Solana wallet.
- Casual sandbox players yang menyukai building, farming, collection dan trading.
- Player yang ingin memperoleh token melalui produksi barang atau jasa yang memiliki permintaan nyata.
- Collector, builder, trader, farmer dan world owner.

### 1.2 Design pillars

| Pillar | Deskripsi |
| --- | --- |
| Creative freedom | World merupakan ruang untuk membangun dan bereksperimen. |
| Social multiplayer | Hingga 100 pemain aktif dapat berinteraksi dalam world yang sama. |
| Player-driven economy | Player memproduksi barang dan memperoleh token melalui perdagangan. |
| Meaningful ownership | World Lock memberikan kepemilikan dan persistence yang nyata pada Solana. |
| Low-cost execution | Gameplay rutin dijalankan melalui MagicBlock, bukan transaksi mainnet per action. |
| Full on-chain state | Tidak ada database off-chain yang menjadi sumber kebenaran game state. |
| Zero developer subsidy | User mendanai biaya protokol dan penyimpanan yang timbul dari aktivitasnya. |
| Sustainable scope | MVP sederhana; tidak membuat MMORPG, combat kompleks, atau ratusan fitur sekaligus. |

### 1.3 Definition of success

Game harus menyenangkan walaupun token tidak mengalami kenaikan harga. Player dapat masuk dengan modal SOL yang transparan, menghasilkan item yang berguna, dan memiliki kesempatan menjual item. Tidak ada jaminan pendapatan, profit, likuiditas atau kenaikan nilai token.

---

## 2. Design decisions

### 2.1 Baseline yang disepakati

| Parameter | Keputusan |
| --- | --- |
| Game title | Blockfolk (approved product name) |
| Genre | 2D multiplayer sandbox / block-building |
| World size | 100 × 60 tile positions |
| World capacity | Maksimum 100 player aktif per world |
| Chunk size | 8 × 8 tiles |
| Chunk count | Maksimum 104 chunk accounts per world |
| Tile layers | Foreground + background |
| Tile ID | `u16` sebagai format awal |
| World generation | Deterministik dari nama, generation ID dan generator version |
| World availability | Nama world tidak dibatasi oleh map buatan developer; tetap ada batas kapasitas dan storage aktual |
| Unlocked world | Public, temporary, dapat di-reset setelah lifecycle selesai |
| Locked world | Dimiliki player dan memiliki persistent on-chain terrain |
| Basic resources | Dirt, rock, lava; boleh diperoleh kembali dari world generation |
| Active world storage | MagicBlock Ephemeral Accounts |
| Permanent world storage | Solana PDA snapshot pages |
| Multiplayer | MagicBlock public Ephemeral Rollup sebagai target awal |
| Currency | Satu SPL token dengan fixed supply, ticker sementara `$LOCK` |
| World ownership | World Lock menggunakan token game |
| Storage funding | SOL dari user yang bertanggung jawab, bukan subsidi developer |
| Gameplay minting | Tidak ada mint `$LOCK` akibat bermain |
| Database off-chain | Tidak digunakan untuk authoritative game state |

### 2.2 Status keputusan

- **REQUIRED**: constraint yang harus dipertahankan (misalnya 100 player, full on-chain dan zero developer subsidy).
- **PROPOSED**: implementasi atau parameter awal yang dapat berubah setelah pengujian (misalnya 2% marketplace fee, interval checkpoint, ukuran inventory).
- **VALIDATION REQUIRED**: kemampuan, performa, biaya, atau mekanisme SDK yang belum dibuktikan oleh prototype.

Angka biaya adalah ilustrasi, bukan quote RPC live. Nama token, jumlah total supply, harga World Lock, aturan unlock, dan jadwal launch belum final.

---

## 3. Core gameplay

### 3.1 Primary gameplay loop

```mermaid
flowchart TD
    A[Connect wallet and fund session] --> B[Enter or generate a world]
    B --> C[Move, break and place blocks]
    C --> D[Collect materials and seeds]
    D --> E[Farm, craft or build]
    E --> F[Trade useful items with players]
    F --> G[Receive LOCK from buyers]
    G --> H{Player goal}
    H -->|Build and own| I[Apply World Lock]
    H -->|Trade and collect| E
    H -->|Withdraw if desired| J[Settle to wallet]
    I --> E
```

### 3.2 Basic mechanics

| Mechanic | Behavior |
| --- | --- |
| Movement | Player berjalan ke kiri/kanan, melompat, jatuh dan berinteraksi dengan collision tile. |
| Break | Player dapat menghancurkan block yang valid, berada dalam jangkauan, dan diizinkan oleh permission world. |
| Place | Player memasang block dari inventory ke posisi yang valid; jumlah inventory berkurang secara authoritative. |
| Collect | Resource hasil break atau harvest masuk ke inventory atau drop yang dapat diambil. Untuk MVP, direct-to-inventory disarankan. |
| Farming | Menanam seed, menunggu waktu tumbuh, kemudian harvest. |
| Crafting | Mengonsumsi material sesuai recipe untuk menghasilkan item yang mempunyai utility. |
| Building | Player menyusun foreground, background dan decorative blocks. |
| Trading | Player membeli/menjual item dengan `$LOCK` melalui mekanisme pertukaran aman. |
| Ownership | Player memasang World Lock untuk memiliki dan menyimpan world secara permanen. |

### 3.3 Initial controls (PROPOSED)

| Input | Action |
| --- | --- |
| A / D atau arrow keys | Move |
| Space | Jump |
| Primary pointer action | Break / interact |
| Secondary pointer action atau selected mode | Place |
| Number keys | Hotbar selection |
| I | Inventory |
| Enter | Chat (jika tersedia) |

Mobile dapat menggunakan virtual joystick, jump button dan tap target. Keyboard/pointer merupakan prioritas MVP. Physics client hanya untuk presentation/prediction; hasil authoritative divalidasi program.

### 3.4 Non-goals

Tidak ada combat, PvP, monster AI, character classes, RPG quest, land map global, breeding, guild, governance, staking yield, paid gambling atau guaranteed play-to-earn dalam MVP.

---

## 4. Player and user experience

### 4.1 Onboarding

1. Player membuka web game dan dapat membaca informasi tanpa wallet.
2. Player connect Solana wallet.
3. Game menampilkan saldo SOL dan estimasi biaya setup, storage deposit serta settlement reserve.
4. Player membuat profile/inventory permanen jika belum ada.
5. Player mengotorisasi session key dengan expiry dan spending limit serta mendanai session sendiri.
6. Player memasukkan nama world, join, lalu mulai bermain.
7. Seluruh action rutin menggunakan session key; tidak ada wallet popup per block.
8. Player dapat menyelesaikan session, menyimpan inventory dan mengambil kembali deposit yang dapat direfund.

### 4.2 Character

MVP menggunakan satu base character dengan animasi idle, walk, jump, fall dan punch/break. Character collision tidak harus menghalangi player lain (PROPOSED) agar 100 player tidak dapat memblokir spawn. Kosmetik dapat ditambahkan kemudian dan tidak memberikan akses eksklusif kepada reward finansial.

### 4.3 Progression

Progression utama berasal dari kepemilikan barang dan kemampuan player menggunakan ekonomi, bukan XP wajib atau karakter class. Target pertama yang natural adalah memperoleh World Lock melalui pembelian atau trading yang sah. Player tidak perlu memiliki world pribadi agar dapat bermain.

| Stage | Player goal |
| --- | --- |
| Beginner | Mengumpulkan basic materials dan memahami building. |
| Farmer / crafter | Memproduksi barang yang dibutuhkan player lain. |
| Trader | Melakukan transaksi dan memperoleh `$LOCK`. |
| World owner | Memiliki dan mengembangkan world permanen. |
| Builder / merchant | Membuat farm, shop, parkour, showcase atau social world. |

---

## 5. World system

### 5.1 Dimensions and tile model

World memiliki koordinat `x = 0..99`, `y = 0..59`. Setiap posisi memiliki dua layer: foreground dan background. Dengan `u16` per layer, terrain raw membutuhkan `100 × 60 × 2 × 2 = 24,000 bytes` sebelum metadata.

Foreground menentukan block solid/collision. Background terutama visual. Air menggunakan reserved tile ID. Bedrock atau batas dunia yang tidak dapat dihancurkan dapat ditambahkan sebagai aturan sistem. Lava pada MVP dapat menjadi building material; aturan damage tidak wajib.

### 5.2 Chunking

```text
chunk_x = floor(x / 8)
chunk_y = floor(y / 8)
local_x = x % 8
local_y = y % 8
local_index = local_y * 8 + local_x
```

`ceil(100/8) × ceil(60/8) = 13 × 8 = 104` chunks. Masing-masing berisi maksimal 64 positions, atau 128 tile IDs untuk dua layer. Chunk tepi memiliki padding; program harus menolak semua koordinat di luar world.

| Component | Size assumption |
| --- | ---: |
| Raw tile payload per full chunk | 256 B |
| Chunk header, identity, version, funder, flags | 64 B (illustrative) |
| Total account data | 320 B (illustrative) |

Layout final wajib diukur dari serialized account, bukan mengasumsikan Rust memory size. Tambahan farming timers, health, item metadata atau permission lokal akan mengubah biaya.

### 5.3 Naming and deterministic generation

Nama dinormalisasi oleh program, misalnya uppercase ASCII `A-Z0-9` dengan panjang 1–24 karakter (PROPOSED). Client Bevy dan program menggunakan aturan canonical normalization yang sama dari shared Rust core.

```text
world_id = SHA256("world:v1" || canonical_world_name)
seed = SHA256("terrain:v1" || world_id || generation_id || generator_version)
```

`generation_id` ditetapkan secara authoritative oleh world lifecycle, misalnya kombinasi slot dan generation nonce yang unik. Seed yang berbeda dapat menghasilkan terrain baru untuk nama yang sama setelah reset. Semua player pada satu lifecycle selalu melihat seed dan generator version yang sama.

- Unlocked world tidak selalu memiliki terrain identik setelah reset.
- Ketika dikunci, generation ID, seed dan generator version dibekukan dan dipersistenkan.
- Generation hanya menyediakan common materials; seed tidak menentukan hadiah bernilai tinggi.
- Bevy client dan Pinocchio program menggunakan shared deterministic Rust game-core, integer math, canonical serialization dan golden test vectors yang sama. Hindari floating-point-dependent terrain generation. TypeScript, jika diperlukan sebagai browser adapter, tidak mengimplementasikan ulang authoritative game rules.
- World PDA untuk kepemilikan harus unik per canonical name; jangan memasukkan generation ID ke identity kepemilikan permanen.

### 5.4 Lazy initialization

Tidak ada kewajiban membuat 104 accounts ketika nama world dimasukkan. Terrain yang belum dimodifikasi direkonstruksi dari seed. Saat chunk pertama kali dimodifikasi, program menginisialisasi ephemeral chunk dari terrain deterministik atau snapshot yang telah disettle.

Player pertama yang memodifikasi chunk mendanai storage deposit. Player berikutnya dapat menggunakan chunk yang sama tanpa membayar deposit chunk baru. Pembuatan chunk bersifat atomic/idempotent; bila dua player membuat chunk yang sama, hanya satu account dan satu pembayaran yang berlaku.

**Bootstrap:** active world header, identitas lifecycle, admission registry dan player session juga membutuhkan storage. Generate terrain secara lokal bisa Rp0, tetapi membuat world online baru tidak dijanjikan Rp0 untuk player yang mendanai bootstrap.

### 5.5 World types

| Property | Unlocked world | Locked world |
| --- | --- | --- |
| Owner | None | Wallet / authority on Solana |
| Building permission | Public | Owner dan authorized builders |
| Terrain generation | Seed + generation ID | Frozen seed + saved changes |
| Active storage | ER ephemeral chunks | ER ephemeral chunks |
| Durable terrain | Tidak | Solana snapshot pages |
| Reset | Setelah close yang aman | Tidak otomatis |
| Resource extraction | Common materials boleh terbarukan | Sesuai terrain dan farming rules |
| Valuable player-owned items | Dibatasi; lihat settlement | Persistent melalui settlement |
| World access | Hingga 100 player | Hingga 100 player; dapat diatur owner sesuai policy |
| Cost | Self-funded temporary storage | World Lock + SOL storage + settlement reserve |

---

## 6. World lifecycle and persistence

### 6.1 State machine

```mermaid
stateDiagram-v2
    [*] --> Absent
    Absent --> UnlockedActive: funded bootstrap
    UnlockedActive --> LockPending: reserve name and freeze
    LockPending --> LockedActive: finalized snapshot and ownership
    LockPending --> UnlockedActive: safe cancellation
    UnlockedActive --> Closing: last player leaves / TTL
    LockedActive --> Closing: last player leaves / TTL
    Closing --> Absent: unlocked cleanup and inventory resolved
    Closing --> LockedDormant: locked checkpoint finalized
    LockedDormant --> LockedActive: fund and restore
    LockedActive --> SettlementPending: checkpoint / ownership transfer
    SettlementPending --> LockedActive: finalize or recover
```

`Closing`, `LockPending` dan `SettlementPending` adalah state eksplisit. Tidak boleh menghapus account hanya karena client disconnect.

### 6.2 Save triggers

| Event | Required behavior |
| --- | --- |
| Generate / join unlocked world | Terrain tetap ER-local; tidak perlu snapshot Solana. |
| Break / place | Update chunk dan inventory dalam authoritative transaction. Tandai dirty. |
| Apply World Lock | Freeze epoch yang relevan; fund metadata, vault dan snapshot pages; finalisasi initial snapshot. |
| Locked world dirty checkpoint | Simpan perubahan sesuai budget dan toleransi kehilangan progress. Interval awal 5–15 menit hanya proposal, bukan kewajiban. |
| Single player leaves | Settle inventory player bila perlu; tidak otomatis menyimpan semua terrain. |
| Last player leaves | Final settlement; untuk locked world simpan dirty terrain, untuk unlocked world selesaikan inventory dan cleanup. |
| Inactive world | Timeout awal 5 menit (PROPOSED); cleanup setelah kondisi aman terpenuhi. |
| World sale / ownership change | Bekukan operasi konflik, finalisasi state, transfer ownership dan hak vault secara atomic pada base layer. |
| Reopen locked world | Muat seed, finalized snapshot epoch dan permission dari Solana; alokasikan chunks secara lazy. |
| ER outage | Stop conflicting transactions; pulihkan committed state dan jalankan recovery protocol. |

### 6.3 Persistence semantics

Full on-chain berarti state authoritative dieksekusi melalui program Solana/MagicBlock dan state ekonomi serta terrain yang dijanjikan durable tersimpan pada Solana. Ephemeral Accounts adalah state ER-local, tidak dijamin tersimpan permanen pada base layer dan tidak dapat di-commit langsung. Oleh karena itu, ini bukan klaim bahwa setiap movement atau perubahan tile langsung finalized di Solana.

- **Unlocked terrain** sengaja disposable; player harus mengetahui bahwa bangunan dapat hilang saat reset.
- **Locked terrain** dapat memiliki perubahan pending. UI membedakan `Pending in ER`, `Saving`, `Saved on Solana` dan `Recovery required`.
- Jangan menjanjikan persistence terbaru ketika settlement belum finalized.
- Snapshot memuat seluruh informasi gameplay yang durable, termasuk block tambahan, farming timestamp dan state object yang diperlukan, bukan hanya tile ID jika fitur membutuhkan metadata.
- Tidak boleh hanya menyimpan hash world di Solana sambil menyimpan payload di cloud. Hash saja tidak menjamin data dapat dipulihkan.

### 6.4 Permanent snapshot format

Pisahkan granularitas execution (104 chunks) dari storage permanen (beberapa pages). Gunakan seed untuk terrain dasar; pilih raw, sparse delta, palette encoding atau RLE berdasarkan ukuran serialized terkecil. Encoding dan decoding harus deterministik, bounded dan diuji pada shared Rust core, native/WASM client, dan SBF program sesuai TDD.

Contoh full raw terrain: tiga pages berisi 8.000 bytes payload, masing-masing dengan header world ID, epoch, page index dan valid length. Batas 8.000 bytes merupakan usulan konservatif, bukan limit SDK yang dijamin. Periksa limit account size, compute, transaction size, commit size dan batch aktual.

Snapshot harus mempunyai manifest (version, page count, epoch, state digest). Hanya manifest finalized yang boleh dibaca sebagai world resmi. Untuk checkpoint multi-transaction, gunakan staging pages/epoch dan pointer switch setelah semua pages terverifikasi. Pertimbangkan tambahan biaya storage sementara jika memakai double buffering.

---

## 7. World Lock and ownership

World Lock merupakan utility utama `$LOCK`: memberi hak eksklusif terhadap nama world, kontrol building permissions dan persistence Solana. Pemilik dapat membangun bisnis, farm atau social world. Nama world bukan NFT terpisah pada MVP; World PDA berisi ownership yang dapat dipindah melalui game program.

### 7.1 Funding components

| Component | Asset | Purpose |
| --- | --- | --- |
| World Lock requirement | `$LOCK` | Ownership utility |
| Persistent storage deposit | SOL | Metadata, vault dan snapshot pages |
| Active storage | SOL | Ephemeral accounts ketika world online |
| Settlement reserve | SOL | Commit, delegation atau base-action fees |

Pisahkan token requirement dari biaya SOL. Developer tidak wajib menukar token player menjadi SOL atau menutup kekurangan akibat volatilitas harga.

### 7.2 Lock token treatment (PROPOSED)

Baseline yang disarankan adalah escrow: sebagian atau seluruh `$LOCK` yang dibutuhkan ditahan pada vault yang dikontrol program selama world terkunci. Opsional activation fee ditransfer ke treasury. Alternatif burn atau non-refundable fee belum dipilih; jangan implementasikan sebelum keputusan final.

Escrow bukan yield staking. Tidak menghasilkan token baru. Hak refund mengikuti ownership bila world dijual, sesuai policy yang dipublikasikan. Biaya storage SOL dapat dikembalikan hanya ketika account ditutup secara sah; menjual world tidak otomatis menutup storage.

### 7.3 Claim flow

1. Validate canonical world name, generation ID dan status belum dimiliki.
2. Quote kebutuhan token, SOL storage dan settlement reserve; user menyetujui batas maksimum.
3. Reserve canonical ownership PDA dan hentikan mutation yang konflik selama lock transition.
4. Escrow token / catat activation fee sesuai aturan final.
5. Allocate dan populate snapshot pages dari state authoritative, bukan payload bebas dari client.
6. Tunggu finalisasi semua pages di Solana; publish manifest dan ownership status.
7. Aktifkan owner permission dan lanjutkan gameplay. Jika gagal, recovery/cancel path harus menjaga token, reserve dan data; tidak ada ownership setengah jadi.

### 7.4 Permissions

| Role | Enter | Break/place | Manage access | Transfer world |
| --- | --- | --- | --- | --- |
| Visitor | Ya, sesuai access rule | Tidak pada locked world | Tidak | Tidak |
| Authorized builder | Ya | Ya | Tidak (default) | Tidak |
| Owner | Ya | Ya | Ya | Ya |

Unlocked world mengizinkan semua admitted players membangun. Owner permissions tidak boleh dipercaya dari cache client; perubahan permission harus memakai authoritative epoch/fencing sehingga stale ER state tidak memberi hak lama setelah revoke atau transfer.

### 7.5 Closure and transfer

Owner dapat menjual world melalui atomic sale yang menyelesaikan harga `$LOCK`, fee, ownership dan hak atas vault. Unlock/abandon policy harus ditetapkan sebelum mainnet. Disarankan tidak ada forced eviction karena inactivity semata. Jika unlock destruktif diperbolehkan, UI wajib menunjukkan bahwa terrain akan hilang, item bernilai harus diselesaikan, dan refund recipient harus jelas.

---

## 8. Items, farming and crafting

### 8.1 Initial item categories

| Category | Examples | Supply policy |
| --- | --- | --- |
| Generated common blocks | Dirt, rock, lava | Renewable dari unlocked world generation |
| Basic building blocks | Wood, brick, glass | Craftable dengan recipe terbatas |
| Seeds | Basic plant seed | Farmable dengan growth interval |
| Decorative items | Colored blocks, furniture | Craftable atau cosmetic purchase |
| Rare items | TBD | Controlled production; tidak muncul dari world reset |
| Currency | `$LOCK` | Fixed token supply |

Air bukan collectible. Tile ID dan inventory item ID boleh memiliki mapping terpisah. Tidak ada kepastian market value pada item tertentu.

### 8.2 Common resources and reset

Player boleh membuat world, mengambil dirt, rock atau lava, keluar, settle inventory, lalu menghasilkan world baru dan mengulangi prosesnya. Ini intentional gameplay, bukan exploit apabila state dan resource generation valid. Common blocks sengaja melimpah dan dapat bernilai sangat rendah.

Batas ekonominya:

- Tidak ada guaranteed NPC buyback menggunakan `$LOCK` untuk common blocks.
- Tidak ada token reward per block destroyed atau per world generated.
- Tidak ada recipe yang mengubah common resources tak terbatas menjadi rare item tanpa bounded input, cooldown, skill, atau supply control yang benar-benar efektif.
- Common resource tidak boleh langsung menjadi token mint input.
- Inventory capacity, stack cap, overflow handling dan item burn harus eksplisit.

### 8.3 Farming

Planting mengonsumsi seed. Program menyimpan item ID, planted timestamp/slot, growth duration dan kondisi harvest. Harvest hanya boleh sekali per tanaman matang dan harus mengubah plant state sekaligus menambah inventory. Waktu authoritative berasal dari runtime yang telah divalidasi; bukan waktu browser.

MVP menggunakan sedikit recipe dan growth rules deterministik. Seed splicing, mutation dan rare-drop system merupakan fitur lanjutan. Bila memakai randomness bernilai ekonomi, gunakan mekanisme yang tidak dapat dipilih ulang oleh client; evaluasi VRF, biaya dan reroll protection.

### 8.4 Inventory

Satu persistent inventory per wallet, dengan ER representation saat aktif. Struktur stack-based, menggunakan integer quantity dan checked arithmetic. Player hanya boleh memiliki satu active inventory authority pada satu execution environment; inventory yang sedang didelegasikan tidak boleh dipakai untuk trade independen di mainnet.

Break/harvest: world state dan inventory credit atomic di ER. Place/craft: inventory debit dan world/item update atomic di ER. Pending items belum dapat dijual atau ditarik sebelum settlement policy terpenuhi.

MVP menghindari valuable player-owned tiles di disposable unlocked world sampai mekanisme escrow/recovery aman. Jika common block ditempatkan pada unlocked world, player diberi peringatan bahwa block tersebut dapat hilang saat reset.

---

## 9. Token and economic loop

### 9.1 Single-token model

`$LOCK` merupakan SPL token transferable dengan fixed maximum supply dan tanpa gameplay emissions. Jumlah supply, decimals, initial allocations, vesting, liquidity plan serta mint/freeze authorities masih TBD. Untuk fixed supply sungguhan, mint authority harus dicabut setelah issuance final atau dibatasi oleh mekanisme yang dapat diverifikasi; keputusan custody wajib didokumentasikan.

SOL hanya untuk blockchain infrastructure, bukan mata uang internal kedua yang digunakan untuk membeli resource. Item inventory adalah barang game, bukan fungible reward token tambahan.

### 9.2 Token flows

```mermaid
flowchart LR
    A[Farmer / Builder] -->|Useful items or service| B[Buyer / Collector]
    B -->|Existing LOCK| M[Marketplace]
    M -->|Net proceeds| A
    M -->|Trading fee| T[Treasury]
    A -->|LOCK| V[World Lock vault]
    V -->|Ownership rights| W[Persistent world]
    W -->|Produce goods| A
    A -->|Optional sale to willing buyer| X[External market]
```

Player memperoleh token dari transaksi nyata dengan pembeli, bukan dari pencetakan token baru oleh game. Token dari vault dapat kembali beredar saat unlock sesuai policy. Token treasury yang dijual juga menambah supply beredar meskipun total supply tetap.

### 9.3 Example trade

Player A menjual 100 decorative blocks dengan harga 100 `$LOCK`. Player B membeli. Dengan contoh fee 2%, seller memperoleh 98 `$LOCK` dan treasury memperoleh 2 `$LOCK`. Tidak ada mint baru. Fee dan pembulatan menggunakan integer base units. Pembeli atau seller mendanai transaction/account fees sesuai aturan transaksi yang ditampilkan.

### 9.4 Token sinks and resource sinks

World Lock escrow mengurangi token yang bebas digunakan selama world terkunci; bukan burn permanen. Marketplace fee, cosmetic sale dan optional lock activation fee mengalirkan token ke treasury. Crafting, building dan harvesting rules mengatur supply item. Tidak semua pengeluaran harus berupa token burn; sink harus memberikan utility yang nyata.

### 9.5 Economic safeguards

| Risk | Policy |
| --- | --- |
| Inflation | No gameplay mint; monitor unlock dan treasury distribution. |
| Lack of demand | Prioritaskan building, cosmetic, social dan collection utility. |
| Common resource oversupply | Diizinkan; tidak ada buyback atau konversi unlimited ke aset langka. |
| Bot farming | Bounded action rate, valid state transition, cost budgets; bot prevention bukan jaminan. |
| Token speculation | Tidak menjanjikan return, floor price, price appreciation atau cash-out. |
| Liquidity | Market-driven, di luar jaminan game. |
| Pay-to-win | Ownership memberi control world; jangan menjual guaranteed financial returns. |

### 9.6 How players earn

Players dapat memperoleh `$LOCK` dengan menjual item yang dihasilkan, collectible, world atau jasa building yang dapat dipertukarkan secara aman. Pembeli harus benar-benar bersedia mengeluarkan token. Bila seluruh user hanya ingin menjual tanpa pembeli, tidak ada economic loop yang berkelanjutan. Fixed supply tidak otomatis menjamin harga stabil.

---

## 10. Monetization

Developer memperoleh revenue dari aktivitas ekonomi, bukan dari mensubsidi gameplay kemudian mengandalkan kenaikan harga token.

| Revenue stream | Initial policy |
| --- | --- |
| Normal gameplay | 0% game fee |
| World generation | 0% game fee |
| Ephemeral storage | Tidak ada markup developer pada MVP |
| Item marketplace | 2% fee (PROPOSED) |
| World sale | 2% fee (PROPOSED) |
| World Lock activation | Optional fixed fee (TBD) |
| Cosmetic shop | Direct sales (later) |

Contoh: volume perdagangan 50.000 `$LOCK` per hari × 2% = 1.000 `$LOCK` gross fee per hari. Ini bukan uang tunai, bukan forecast dan belum dikurangi biaya bisnis. Revenue protokol MagicBlock bukan revenue developer. Deposit storage refundable bukan pendapatan developer.

Zero subsidy mengurangi exposure per player, tetapi developer masih menanggung deployment, website, audit, tooling, marketing dan infrastruktur milik developer. Tidak ada asumsi public RPC atau ER dapat melayani skala besar tanpa batas.

Sebelum token bernilai nyata atau marketplace dibuka ke publik, lakukan legal review atas token issuance, perdagangan, penggunaan aset kripto sebagai unit pertukaran game, pajak, perlindungan konsumen dan yurisdiksi target termasuk Indonesia. Jangan meluncurkan mekanik deposit-to-win, wagering, atau promosi profit terjamin.

---
## 11. Player fees and cost model

### 11.1 Funding principle

**No developer-funded player transactions.** Player must authorize and fund the required SOL balance, ephemeral storage, persistent storage, delegation and settlement for their own activity. World owner funds durable world infrastructure and provides a bounded settlement reserve for shared world activity; other players fund their own sessions and newly allocated chunks unless a player explicitly volunteers to cover them.

The term *sponsor* in MagicBlock means the account that supplies ephemeral storage lamports. It does not have to belong to the developer. Sponsor account setup, authorization, refund delivery and fee-payer funding must be verified against the deployed SDK. Do not promise that merely connecting a wallet grants a ready-to-use funded sponsor.

### 11.2 What is free and what costs SOL?

| Action | User charge | Conditions / payer |
| --- | --- | --- |
| Open game, connect wallet | Free | No on-chain write required. |
| Browse known worlds / read state | Free to user | RPC access; service limits apply. |
| Generate terrain locally | Free | Seed computation only. |
| Bootstrap a new online world | Storage deposit / setup | Initiating player funds header and admission state if required. |
| Create persistent player profile / inventory | SOL storage deposit + base transaction fee | Player. |
| Create session key / fund ER | Setup, storage and possible delegation charge | Player. |
| Join active world | Zero incremental ER fee | Existing funded session and admission state; new allocations may cost. |
| Walk, jump, interact | Zero normal ER transaction fee | Current public ER policy. |
| Break / place in existing chunk | Zero normal ER transaction fee | No new storage or settlement. |
| First modification of new chunk | Refundable ER storage deposit | First modifier funds allocation. |
| Pick up, drop, plant, harvest, craft | Zero normal ER transaction fee | Existing accounts; extra storage may cost. |
| Chat (if implemented) | Zero normal ER transaction fee | Bounded on-chain message storage; no perpetual chat archive guarantee. |
| Leave world | No fee for normal ER leave instruction | Inventory settlement or other base actions may cost. |
| Save inventory to Solana | Delegation/commit/base-layer costs as applicable | Player's pre-funded reserve. |
| Apply World Lock | `$LOCK` + SOL deposit + settlement costs | Claimant. |
| Locked-world save / restore | SOL storage and protocol costs as applicable | Owner's bounded world reserve; no developer fallback. |
| Modify permissions | Zero normal ER fee if eligible | Base-layer finalization may cost. |
| Trade item / world | Marketplace fee + applicable network/storage costs | Disclosed buyer/seller payer. |
| Withdraw tokens / recover SOL | Applicable network and settlement fee | Player. |

The game is **free of per-action developer charges**, not a zero-SOL-entry game. A wallet without sufficient SOL can browse or preview locally but cannot initiate an unfunded authoritative action. No automatic top-up from developer treasury.

### 11.3 Reference inputs (15 December 2026)

| Input | Reference value |
| --- | ---: |
| SOL price for illustration | Rp1,025,000/SOL (assumption from prior discussion, not live price quote) |
| Lamports per SOL | 1,000,000,000 |
| ER normal transaction fee | 0 SOL under current public release |
| ER ephemeral storage | `(data_bytes + 60) × 32` lamports |
| Solana persistent storage reference | `(data_bytes + 128) × 2,575` lamports |
| Nominal delegation session charge | 0.003 SOL per delegated account, capped by its deposit |
| Commit charge after first | Nominal 0.001 SOL, subject to deposit cap; live charges separate |
| Top-up helper setup charge | 0.0003 SOL mainnet; devnet differs |

Solana Foundation reports the 2,575 rate active since 9 December 2026; later reductions are not assumed active. Query the actual cluster using `getMinimumBalanceForRentExemption` and simulation. MagicBlock pricing and validator configuration may change. See [R1]–[R4].

### 11.4 Ephemeral world: modify all 104 chunks

```text
chunk_payload = 8 × 8 × 2 layers × 2 bytes = 256 bytes
chunk_data = 256 + assumed 64 bytes header = 320 bytes
chunk_deposit = (320 + 60) × 32 = 12,160 lamports
world_deposit = 104 × 12,160 = 1,264,640 lamports
              = 0.00126464 SOL ≈ Rp1,296
```

| Modified chunks | Deposit (SOL) | Approx. IDR |
| ---: | ---: | ---: |
| 0 | 0 | Rp0 |
| 1 | 0.00001216 | Rp12 |
| 10 | 0.00012160 | Rp125 |
| 50 | 0.00060800 | Rp623 |
| 104 | 0.00126464 | Rp1,296 |

This is terrain storage only. A single player funding every chunk needs this amount in addition to onboarding, bootstrap, inventory and settlement reserves. If several players fund chunks, each funds only their own allocation. Under current policy, 6,000 valid block modification transactions have no ordinary ER transaction fee; both layers would mean up to 12,000 tile positions to modify. The number of valid actions depends on air, indestructible boundaries and inventory. Repeated edits of an allocated chunk do not increase its storage deposit unless data size grows. Deposits are refundable on successful closure, not immediately when the funder leaves.

### 11.5 Permanent world snapshot scenarios

Assume pages hold up to 8,000 payload bytes with 64 bytes of app metadata per page. Formula includes the 128-byte Solana overhead per account. No separate metadata/vault charges included.

| Payload size | Pages | SOL deposit | Approx. IDR |
| ---: | ---: | ---: | ---: |
| 0 B (seed-only; no terrain pages needed) | 0 | 0 | Rp0 terrain only |
| 1,000 B | 1 | 0.00306940 | Rp3,146 |
| 4,000 B | 1 | 0.01079440 | Rp11,064 |
| 8,000 B | 1 | 0.02109440 | Rp21,622 |
| 12,000 B | 2 | 0.03188880 | Rp32,686 |
| 24,000 B | 3 | 0.06328320 | Rp64,865 |

Raw 24 KB is not a guaranteed maximum for the full gameplay state: farm timers, permission lists, object metadata, manifest, world header and staging copies add bytes. Compression is data-dependent. Reusing an allocated account does not require the same storage deposit per save; growing or staging new accounts may require more SOL. Deposit is tied up while the account exists. A `World Lock` does not mean indefinite free checkpointing or unlimited infrastructure.

For comparison, 104 persistent 320-byte chunk PDAs require 0.1199744 SOL (~Rp122,974) terrain deposit. Delegating all 104 accounts costs roughly 0.312 SOL at the nominal session charge before deposit caps and extra fees. This is why the design prefers ER-local active chunks and fewer permanent pages.

### 11.6 Onboarding example

| Component | Approximate cost / reserve |
| --- | ---: |
| Persistent inventory, assumed 512 data bytes | 0.001648 SOL (~Rp1,689), refundable on valid closure |
| ER player session, assumed 128 bytes | 0.000006016 SOL (~Rp6), refundable |
| Top-up helper setup (if used) | 0.0003 SOL (~Rp308) |
| Example single delegated account deposit | 0.00282–0.00332 SOL (~Rp2,891–3,403) |
| All 104 ephemeral terrain chunks (optional maximum) | 0.00126464 SOL (~Rp1,296), refundable |
| Additional session authority / sponsor / player profile / header / admission / base fees / settlement reserves | TBD by prototype |

Target starting balance: **0.01 SOL (~Rp10,250) as a design hypothesis, not a proven minimum**. Multiple delegated accounts or persistent profile allocations can exceed it. Do not show this as guaranteed total price until an end-to-end live simulation has been measured. Display itemized up-front cash requirement and expected non-refundable charges separately.

### 11.7 Delegation and commit budgeting

MagicBlock documentation verified on 19 November 2026 describes a deposit funded at delegation, with session and eligible commit charges deducted on undelegation up to the deposit amount. Example deposit accounts require approximately 0.00282–0.00332 SOL depending on seeds. Without delegated fee payer, ordinary commits stop after 10; final commit-and-undelegate remains available. With a configured fee payer and validator vault, extra live charges apply per committed account from commit 26 (documented live validator rate 0.001 SOL). Base Actions and callbacks may separately charge.

Avoid re-delegation per block or per individual player join/leave. Select commit frequency from measured budget, dirty pages, commit count and durability requirements. Reserve fees for finalization before accepting mutations that create settlement obligations. Do not allow arbitrary third parties to drain shared owner reserves.

### 11.8 Cost ownership and cleanup rules

- Track canonical refund entitlement for each chunk or dedicated user-funded sponsor vault. Verify the protocol's native refund semantics; do not assume arbitrary refund routing.
- A player leaving cannot unilaterally close shared chunks. Deposit can remain locked while other players use the world. Disclose this before funding.
- World owner funds restore, checkpoint and final save for locked worlds; visitors do not silently charge the owner for unrelated player inventory operations.
- Require explicit bounded reserves for settlement and any future cleanup before admitting economic actions. Insufficient reserve rejects new economic actions or moves world to read-only safe state; never silently charge developer.
- Cleanup must be executable by an authorized/permissionless caller after expiry, with pre-funded payer authority and a defined incentive or crank funding if needed. Program cannot run itself on a timer. If no caller is available, accounts may remain pending and deposits remain locked. Test disconnect/offline payer scenarios.

---

## 12. Technical architecture

### 12.1 Components

| Layer | Technology / responsibility |
| --- | --- |
| Game client | Rust + Bevy (native and WASM) |
| Application UI | Bevy UI |
| Smart contract | Rust + Pinocchio |
| Architecture | Arctis game and monorepo conventions; see TDD |
| Shared logic | Pure Rust game-core and game-protocol |
| Workspace | Cargo Workspace |
| Browser adapter | Rust WASM preferred; minimal TypeScript bridge only if needed |
| MagicBlock program SDK | `ephemeral-rollups-pinocchio` |
| Base settlement | Solana |
| Real-time execution | MagicBlock public Ephemeral Rollup |
| Session authentication | Scoped MagicBlock-compatible session keys |
| Networking | Base RPC + ER RPC/router + WebSocket subscriptions |
| Persistent storage | Solana program accounts |
| Runtime temporary storage | ER Ephemeral Accounts |
| Token | SPL Token program |
| Load testing | Custom transactions and MagicBlock REDLINE if compatible |

A static frontend can use normal hosting and local rendering caches. No PostgreSQL, Redis, Firebase, S3, or traditional dedicated server is required as authoritative game storage. Optional read-only indexing or RPC caching is acceptable only if all required state can be reconstructed from authoritative on-chain/ER sources; no off-chain database dependency for MVP. This does not imply no hosting or infrastructure costs.

```mermaid
flowchart TD
    C[Bevy client: native or WASM] --> R[RPC routing and WebSocket]
    R --> ER[MagicBlock Ephemeral Rollup]
    R --> S[Solana base layer]
    ER --> A[104 independent active chunks]
    ER --> P[Independent player sessions]
    ER --> I[Delegated inventory / staging state]
    ER -->|Authenticated program settlement| S
    S --> W[World registry and ownership]
    S --> T[Snapshot manifest and pages]
    S --> V[SPL token vault and market]
    S --> U[Finalized player inventory]
```

### 12.2 Execution placement

| Operation | Layer |
| --- | --- |
| Local rendering and input prediction | Client; not authoritative |
| Move, jump, validate collision | ER |
| Break, place, plant, harvest | ER |
| Active world initialization / cleanup | ER plus base funding/routing when required |
| Snapshot encoding / staging | ER program |
| Commit / authenticated base action / finalize | ER to Solana |
| Claim canonical world name | Solana coordination + ER snapshot |
| World owner, token vault, persistent snapshot | Solana |
| Persistent inventory transfer / marketplace sale | Solana after relevant state settled |
| Token withdrawals | Solana / supported ER settlement flow |

### 12.3 Trust boundaries

The game client is untrusted. Rust program rules validate actions, authorization, tile state and asset balances. MagicBlock is an additional execution/trust/availability boundary; evaluate public ER validator assumptions, commit verification, recovery and service limits before production. An ER-local account is not an L1 account, even though its transitions are program-executed. Do not claim identical security/finality to Solana mainnet for unsettled state.

---

## 13. On-chain account model

Account names, seeds and byte sizes below are conceptual, not final Pinocchio binary layouts. See TDD for protocol design and validation requirements.

| Account | Location | Purpose |
| --- | --- | --- |
| `GameConfig` | Solana; read-only during routine gameplay | Token mint, fee parameters, generator versions, pause flags. |
| `WorldRegistry` | Solana | Canonical name hash, persistent owner, lock status, active epoch/routing authority as needed. |
| `WorldSnapshotManifest` | Solana | Finalized snapshot epoch, encoding, page count, digest. |
| `WorldSnapshotPage` | Solana / delegated for settlement | Serialized terrain payload and version. |
| `WorldLockVault` | Solana | SPL token escrow and ownership-linked rights. |
| `WorldPermission` | Solana / ER-compatible representation | Builder authorization and permission epoch. |
| `ActiveWorld` | ER-local | Generation ID, seed, lifecycle status, admission metadata, deadline. |
| `WorldChunk` | ER-local | Tile IDs, chunk epoch, sponsor identity, dirty flags and optional tile state. |
| `AdmissionSlot` | ER-local / coordinated as needed | One admitted wallet/session lease, expiry, generation. |
| `PlayerProfile` | Solana | Wallet identity and persistent metadata. |
| `PlayerInventory` | Solana / delegated | Stack counts, settlement nonce, available/locked state. |
| `PlayerSession` | ER-local | Current world, position, velocity, last valid action/tick, expiry. |
| `SettlementRecord` | Solana / delegated staging | Epoch, expected pages, inventory delta/receipt state, finalization status. |
| `SponsorVault` | User-funded, compatible with ER | Temporary storage and cleanup reserve; refund attribution. |
| `MarketListing` | Solana | Seller, reserved item quantity, token price, expiry, listing nonce. |

```text
WorldRegistry PDA   = ["world", canonical_name_hash]
SnapshotManifest    = ["snapshot", world_registry]
SnapshotPage        = ["page", world_registry, epoch, page_index]
ActiveWorld         = ["active", world_id, generation_id]
WorldChunk          = ["chunk", active_world_id, chunk_x, chunk_y]
PlayerProfile       = ["player", wallet]
PlayerInventory     = ["inventory", wallet]
PlayerSession       = ["session", wallet, session_nonce]
AdmissionSlot       = ["slot", active_world_id, slot_index]
MarketListing       = ["listing", seller_wallet, listing_nonce]
```

Use fixed-width little-endian numeric seed bytes and domain separation; hash long names to satisfy PDA seed limits. All identity, owner/program, bump, generation, epoch, size and bounds checks must be enforced. ER-local PDA creation uses the actual supported MagicBlock CPI flow, not an assumed ordinary Solana account initialization flow. Use the supported Pinocchio integration and explicit account validation defined in TDD.

For the 100-player cap, use 100 leased admission slots or a bounded admission registry that is written only on join/leave/expiry. No shared writable presence account on each movement. Ensure unique wallet/session admission and at most one active authoritative inventory lease across all worlds.

**Global routing requirement:** unlocked worlds need a canonical lifecycle and execution environment. MVP should pin a deterministic route/validator for each world (initially one compatible ER) and prevent two authoritative instances of the same name/generation from accepting competing mutations. Multi-ER migration requires on-chain fencing/lease coordination; a purely ER-local registry across unrelated validators is not enough. Any additional base-layer registry cost must be included in the bootstrap budget.

---

## 14. Multiplayer and concurrency

### 14.1 Target

100 concurrent players per world is a mandatory design target, not a verified throughput claim. All players should be able to break/place blocks at approximately the same time and see changes promptly. Transactions touching disjoint writable accounts can potentially execute in parallel; shared writable accounts serialize/conflict depending on scheduler behavior.

| Chunk size | Accounts per 100 × 60 world |
| --- | ---: |
| Whole world | 1 |
| 32 × 32 | 8 |
| 16 × 16 | 28 |
| **8 × 8 (baseline)** | **104** |
| 4 × 4 | 375 |
| 1 × 1 | 6,000 |

Two users modifying different chunks and independent inventories can avoid direct terrain write contention. Users modifying the same chunk are serialized even if tile coordinates differ. Different chunks can still conflict through shared fee payer, inventory, sponsor vault, statistics, admission or cross-chunk collision accounts. Actual SDK scheduler and fee-payer treatment must be profiled. Do not assume 104 chunks imply 104 truly parallel CPU workers.

### 14.2 Access model

| Account | Move | Break / place |
| --- | --- | --- |
| GameConfig | Read | Read |
| World metadata / permissions | Read | Read |
| PlayerSession | Write | Read or write (cooldown) |
| Relevant terrain chunk(s) | Read | Target chunk write; neighbors read if needed |
| PlayerInventory | None | Write |
| World-wide statistics | None | None on critical path |

Read/write conflicts also matter. Use independent player-funded transaction signers/fee payers and avoid a single global writable payer if feasible. Creation and settlement may use shared vaults, but routine block actions should not touch them unnecessarily.

### 14.3 Synchronization strategy

- Render at 60 FPS and run local presentation physics smoothly.
- Initial network movement rate: 10 Hz per player; block action cap: 4/s/player (PROPOSED).
- Use client-side prediction for own movement, interpolation for remote movement, authoritative correction with sequence numbers and timestamps.
- Send input or bounded movement intent, not unrestricted authoritative coordinates. Validate speed, jump, collision, elapsed time and world membership.
- Subscribe to ER chunk/session changes. On reconnect, fetch authoritative snapshot/state and reconcile sequence gaps before applying new deltas.
- Use interest management where feasible; avoid fan-out of all 100 players' full states to all clients on every tick if unnecessary.

### 14.4 Capacity model

```text
100 players × (10 movement tx/s + 4 block tx/s) = 1,400 tx/s/world
10 full active worlds = 14,000 tx/s aggregate
```

This is an unbatched worst-case design workload, not measured MagicBlock capacity. Network and subscriptions, compute units, conflicts, failed actions and settlements add load. If one validator cannot sustain it, optimize rate, batching and partitioning without silently lowering the 100-player product requirement. Multi-world scaling must not split one atomic gameplay interaction across incompatible execution environments.

---

## 15. Program instructions and validation

Logical instruction names (implementation may split or combine them):

| Group | Proposed instructions |
| --- | --- |
| Player | `initialize_player`, `open_session`, `fund_session`, `revoke_session`, `close_session` |
| World | `bootstrap_world`, `join_world`, `heartbeat`, `leave_world`, `expire_slot`, `begin_close_world`, `finalize_close_world` |
| Gameplay | `move_player`, `initialize_chunk`, `break_block`, `place_block`, `plant_seed`, `harvest`, `craft_item` |
| Ownership | `begin_world_lock`, `finalize_world_lock`, `cancel_world_lock`, `grant_builder`, `revoke_builder`, `transfer_world`, `unlock_world` (only after policy final) |
| Settlement | `begin_checkpoint`, `write_snapshot_page`, `schedule_settlement`, `finalize_checkpoint`, `settle_inventory`, `recover_settlement` |
| Trading | `create_listing`, `cancel_listing`, `purchase_listing`, `create_world_listing`, `purchase_world_listing` |
| Funding | `fund_world_reserve`, `close_chunk`, `refund_storage`, `withdraw_unused_reserve` |

### 15.1 Break block invariants

```text
validate session authority, expiry, generation, admission slot
validate world status and current permission epoch
validate coordinate, layer, reach, action cooldown, target tile
validate inventory capacity and correct chunk account
if tile is breakable:
    set tile to Air (or update damage state)
    credit exact permitted item to player inventory
    update local chunk version / dirty flag and player action nonce
else:
    reject or no-op without reward
```

The tile mutation and inventory credit must succeed or fail together within the same ER transaction. When two players break one tile simultaneously, exactly one successful destruction/credit occurs (or correct serialized damage if implementing multi-hit). Client-side prediction is cosmetic only.

### 15.2 Place block invariants

Validate authority, permission, occupancy, reach, collision safety, item type, quantity and settlement reserve. Debit inventory and place tile atomically. Reject replayed generation/session nonces, out-of-bounds coordinates and account substitution. A tile cannot be placed inside protected spawn/boundary or invalid object location.

### 15.3 Marketplace invariants

A listing reserves the exact item quantity, preventing double sale. Purchase validates buyer/seller, canonical token mint, listing version, expiry, exact price and maximum slippage/fee if applicable. Transfer item and token in one base-layer transaction when both states are accessible. If delegated state is involved, finalize required settlement first; do not use stale mainnet balances. Cancellation releases item once. Ownership sale follows analogous checks with vault rights and world epoch.

---

## 16. Settlement and recovery

### 16.1 Critical technical requirement

MagicBlock Ephemeral Accounts **cannot be directly committed to Solana**. The design must prove a secure bridge from ER-local chunks to durable base-layer snapshot pages and inventories. The likely approach is to allocate a small number of persistent PDAs, delegate or use authenticated supported settlement actions, copy validated state from ER-local chunks into them, and finalize back to Solana. This is an architectural proposal, not a tested integration. [R2], [R3], [R5]

Do not accept arbitrary client-supplied snapshot bytes as authoritative, or allow a signature by the world owner alone to create inventory/value. Prefer program-generated or program-validated state and settlement receipts under the actual MagicBlock security model.

### 16.2 Checkpoint protocol (proposed)

1. Begin checkpoint with monotonic epoch and reserve budget. Freeze conflicting writes for MVP; optimize later with versioned copies.
2. Collect dirty chunks and validate canonical identities, versions and tile state. Encode bounded snapshot pages inside authoritative program flow.
3. Prepare delegated persistent snapshot/receipt accounts or supported base actions. Stage new data without changing finalized manifest pointer.
4. Schedule authenticated settlement; track pending intent and signature/status, not just client success.
5. Verify all pages and relevant economic deltas finalized for the same epoch. Finalize manifest pointer and mark receipts consumed.
6. Reopen gameplay or close inactive world. Refund ephemeral storage only after no needed state remains.

Multi-account commits are not assumed atomic across multiple transactions or across ER/L1. A two-phase state machine with idempotent finalization and explicit retry/abort rules is required. If no safe atomic or recoverable approach exists, narrow features or revise account model before real-value launch.

### 16.3 Inventory / terrain consistency

A locked world rollback must not restore a mined block after its item has already been sold on Solana, and a rollback must not restore inventory spent on durable placed items. Use a shared settlement epoch/receipt protocol or restrict transfer of affected pending inventory until all required state is finalized. Track consumed receipts/nonces on-chain; retries are idempotent. Validate that one inventory cannot be used concurrently in two ERs or in the base market while delegated.

For disposable common-resource worlds, generating new common blocks is intended. This is distinct from duplicating an already-settled inventory item, replaying harvest receipts, or recovering a spent rare item. Pending valuable activity must have explicit recoverability or loss semantics; do not expose unsafe functionality in MVP.

### 16.4 Failure modes

| Failure | Required response |
| --- | --- |
| Client disconnect | Lease expires; no deletion solely due to disconnect. Reconnect restores authoritative state. |
| ER transaction rejected | Roll back prediction; do not grant item or debit twice. |
| ER restart / state loss | Restore last finalized locked snapshot; freeze affected economy until outstanding receipts reconciled. Unlocked terrain may reset. |
| Partial checkpoint | Preserve previous manifest; retry missing pages or safely abort according to receipt state. |
| Settlement pending / timeout | Do not declare save finalized or release reserved assets. Retry safely. |
| Insufficient SOL reserve | Block new settlement-dependent mutations; show funding requirement. No treasury fallback. |
| Owner offline | Pre-funded authorized cleanup/settlement path; if not possible, hold state pending and surface status. |
| Duplicate close/refund | Idempotent close with canonical beneficiary and once-only receipt. |
| Permission/ownership change during gameplay | Fence old epoch; stale requests fail. |

---

## 17. Security and economic integrity

### 17.1 Security rules

- Treat all clients, supplied coordinates, item quantities, seeds, timestamps and account lists as untrusted.
- Enforce program/account ownership, canonical PDA derivation, signer authority, mint identity, session expiry and generation/epoch consistency.
- Use bounded integers and checked arithmetic, deterministic serialization and strict maximum account sizes.
- Session keys must be short-lived, revocable and scoped to allowed gameplay. No unrestricted transfer, owner change, reserve withdrawal or wallet custody with session keys.
- Prevent replay, double credit, double spend, race condition in chunk creation, double listing, unauthorized close, refund redirection and stale ownership.
- Limit action frequency, session allocation and storage growth per payer. User-funded costs reduce subsidy abuse but do not prevent botting or network denial of service.
- Program upgrades and administrative powers must be transparent; consider multisig and controlled upgrade authority. No hidden admin power to confiscate user token or change ownership arbitrarily.
- Public user-generated names/content require reporting and moderation policy before broad launch. Avoid storing sensitive chat data permanently on-chain.

### 17.2 Economic monitoring

Track active players, retention, completed trades, unique buyers/sellers, real demand for items, resource generation/sinks, locked world count, settlement cost/user, reserve failures, and liquidity separately. On-chain wallets are not equivalent to unique humans. Do not optimize metrics using fake volume, wash trading or misleading reward promises.

---

## 18. User interface

| Screen | Minimum requirements |
| --- | --- |
| Landing / connect | Play, wallet, network indicator, game description. |
| Onboarding funding | Itemized SOL deposit vs. consumed fee; max authorization; session expiry; no hidden auto-charge. |
| World navigator | Enter world name, current owner/lock indicator, active status, player count if available. |
| Game viewport | 2D tilemap, player characters, camera, selected target, action feedback. |
| Hotbar / inventory | Item stacks, available vs pending items, capacity and selected item. |
| World status | Public/private, generation, occupancy, funding state, persistence warning and last finalized save. |
| World Lock dialog | Token requirement, SOL storage quote, settlement reserve, refund/ownership rules, explicit approval. |
| Trade UI | Item, quantity, total token price, marketplace fee, network cost, settlement status. |
| Session / withdrawal | Balance, sponsor deposits, reserved SOL, settled assets, disconnect/revoke/close/retry. |

Design should be original pixel-art or simple 2D visuals. Prioritize readable UI and fast loading. Avoid wallet signature popups during routine gameplay; wallet approval remains necessary for sensitive financial operations. Show `Not saved` clearly on unlocked worlds and `Pending` versus `Finalized` on locked worlds.

---

## 19. MVP scope and roadmap

Development order prioritizes eliminating architectural risk before token launch. Time estimates are aggressive proposals for a solo developer using existing assets and coding assistance; not commitments. Offline prototype may take approximately one week; integrated alpha could take 3–6 weeks or longer depending on SDK settlement and load-test results. Production real-value release is a separate milestone.

### Phase 0 — Technical feasibility spike

- [ ] Pin Bevy, Pinocchio, Solana and MagicBlock SDK versions; verify native/WASM/SBF builds and deployed validator compatibility according to TDD.
- [ ] Create user-funded ER sponsor and session without developer subsidy.
- [ ] Create/modify/close ER-local account and verify refund beneficiary while original payer is offline.
- [ ] Demonstrate ER-local chunk → persistent PDA snapshot → finalized Solana restore.
- [ ] Demonstrate atomic/recoverable world + inventory settlement and failure handling.
- [ ] Measure real account sizes, delegation, commit, setup and base transaction costs.

**Exit gate:** no off-chain authoritative storage, no developer payer, and durable recovery proven. If this fails, revisit design before implementing financial systems.

### Phase 1 — Offline gameplay

- [ ] Bevy tilemap, character movement, jumping and shared deterministic Rust collision.
- [ ] 100 × 60 deterministic terrain with generator test vectors.
- [ ] 8 × 8 chunks, break/place and stack inventory.
- [ ] World name navigator and reset preview.

### Phase 2 — Online gameplay

- [ ] Wallet/session key integration and self-funded onboarding.
- [ ] Canonical world bootstrap, 100-slot admission and timeout.
- [ ] ER chunk lazy creation, atomic break/place, synchronization and reconnect.
- [ ] First two clients observe consistent changes; then 10, 50 and 100 simulated clients.
- [ ] Safe cleanup and player-funded refund handling.

### Phase 3 — Persistent worlds

- [ ] Snapshot encoding/pages, dirty checkpoint and recovery.
- [ ] Test SPL token with fixed-supply policy.
- [ ] World Lock claim, permissions, lock reserve and dormant restore.
- [ ] Owner transfer fencing and durable inventory consistency.

### Phase 4 — Economy and alpha

- [ ] Dirt, rock, lava; basic building materials, seeds and small recipe set.
- [ ] Farming and harvest, item listing and atomic trade.
- [ ] Marketplace fee configuration; fee and deposit UX.
- [ ] Test world sales, refunds, inventory settlement and cash-out on test environment.
- [ ] Closed alpha, balancing, retention and demand validation.

### Phase 5 — Production readiness

- [ ] Security audit and fuzzing/property tests.
- [ ] Public ER capacity, RPC costs and operational funding validated.
- [ ] Legal review, published token policy and clear user disclosures.
- [ ] Mainnet release only after security and settlement gates pass; no speculative presale required for MVP.

Deferred: combat, pets, rare loot, governance, staking, large recipe tree, real-value incentives, guilds, complex NFT system, cross-chain support, and advanced marketplace discovery.

---

## 20. Testing and release gates

### 20.1 Performance targets (PROPOSED)

| Scenario | Initial acceptance target |
| --- | --- |
| Concurrent active players in one world | 100 |
| Player 101 | Rejected until valid slot is free |
| Sustained workload | 1,400 tx/s unbatched target |
| Burst workload | 3,000 tx/s target |
| Block action confirmation | p95 <150 ms target, measured end-to-end on realistic networks |
| Different chunk updates | No lost update |
| Same chunk / same tile contention | Valid serialized state, no double item |
| WebSocket reconnect | Full reconciliation, no phantom players or blocks |
| Checkpoint and restore | Exact finalized state reproduction |

Measure successful throughput, failure/retry rate, p50/p95/p99 latency, bandwidth, CPU/compute, account contention, subscription fan-out and costs. Run hot-spot and distributed action tests; do not benchmark only independent counter transactions. Target figures are not claims about MagicBlock capacity.

### 20.2 Correctness and cost tests

| Test | Acceptance criterion |
| --- | --- |
| Two clients generate same world lifecycle | Bit-identical tile state |
| New unlocked lifecycle | New generation ID; no stale chunk replay |
| First-modifier race | One chunk allocation; correct payer and refund entitlement |
| Two users break same tile | At most one successful destruction and permitted credit |
| Place, craft, harvest | Inventory conserved; failed action has no partial debit |
| World Lock concurrent claim | One canonical owner; losing claim does not lose lock funds |
| Unauthorized modification | Rejected by program regardless of client UI |
| Settlement interruption | No spendable duplicate asset; retry recovers or safely blocks |
| Finalized locked world reopen | Same terrain, permissions and durable object metadata |
| Unlocked reset | Common resources renew as designed; no receipt replay |
| Offline sponsor cleanup | No developer payer; refund follows canonical rules or remains pending explicitly |
| No SOL balance | No unfunded mutation/hidden fee |
| Full world funding | Actual measured cost reconciled with user-facing quote |
| Marketplace | Atomic trade, no double listing, correct fee rounding |
| Token supply | No gameplay mint authority; expected total supply invariant |

### 20.3 Release gates

**Do not enable real-value assets** until world/inventory settlement recovery, user-funded cleanup, canonical world routing, security audits and legal requirements are satisfied. If 100-player tests fail, optimize and retest. Document current limits honestly rather than presenting targets as production results.

---

## 21. Open decisions and risks

| Topic | Status / next action |
| --- | --- |
| Game name / branding | Blockfolk — approved by project owner. Trademark clearance, domain and public identity remain pending. |
| Token name, supply, decimals, initial distribution, vesting | TBD; fixed supply required. |
| Lock amount, escrow vs burn, activation fee, unlock policy | Escrow proposed; choose exact policy before implementation. |
| World trading refund rights and storage ownership | Define and test transfer semantics. |
| Full on-chain snapshot path | Critical validation; confirm authenticated ER → persistent account copying and finalization. |
| Inventory/terrain atomic durability | Critical validation; design receipts/fences and prove no duplication on outage. |
| User-funded bootstrap and cleanup | Critical validation; identify actual delegated sponsor/authority, reserve, crank and refund model. |
| One authoritative unlocked world across ERs | MVP pin route; validate global registry cost and fencing before multi-ER scale. |
| Checkpoint interval | Budget/dirty-state driven; proposed 5–15 min only. |
| Snapshot encoding and page size | Prototype and benchmark actual serialized payload/commit limits. |
| Fee quotes | Use live RPC and validator pricing, not hardcoded historical values. |
| 100-player throughput | Not benchmarked; load test actual instructions. |
| Item rules and recipes | TBD; common-resource generation intentionally unlimited. |
| Marketplace 2% fee | Proposed, configurable and disclosed. |
| Public ER/RPC pricing and availability | Verify limits, region and possible dedicated infrastructure costs. |
| Legal and regulatory scope | Required before real-value token launch; no legal compliance claim yet. |

### 21.1 Non-negotiable guardrails

1. No developer subsidy of player-specific storage or execution costs.
2. No off-chain authoritative world or economic database.
3. No gameplay-driven inflation of `$LOCK` supply.
4. No mandatory World Lock purchase just to participate; base onboarding still requires self-funded SOL.
5. Support up to 100 concurrent players as design target, with proof before advertising it as delivered.
6. Keep common materials renewable; prevent rare-asset/inventory duplication and unlimited token conversion.
7. A locked world is durable only for successfully finalized state; no hidden reset or false persistence claim.
8. User-funded costs and risks must be visible before committing funds.

---

## 22. Technical references

References checked for this document on 15 December 2026. SDKs, pricing, cluster features and validator builds can change; use the currently deployed versions and live quotes for implementation.

- **[R1] MagicBlock — Pricing:** https://docs.magicblock.gg/pages/overview/additional-information/pricing.md
- **[R2] MagicBlock — ER Fees, Commits, and Refunds:** https://docs.magicblock.gg/pages/ephemeral-rollups-ers/introduction/fees-and-commit-economics.md
- **[R3] MagicBlock — Ephemeral Accounts:** https://docs.magicblock.gg/pages/ephemeral-rollups-ers/introduction/ephemeral-accounts.md
- **[R4] Solana Foundation — Reduced Rent:** https://solana.com/upgrades/reduced-rent
- **[R5] MagicBlock — Developer skill / architecture guidance:** https://github.com/magicblock-labs/magicblock-dev-skill
- **[R6] MagicBlock — Validator source:** https://github.com/magicblock-labs/magicblock-validator
- **[R7] MagicBlock — Examples:** https://github.com/magicblock-labs/magicblock-examples
- **[R8] MagicBlock — Session Keys:** https://docs.magicblock.gg/pages/tools/session-keys/introduction.md
- **[R9] Solana — Account structure:** https://solana.com/developers/docs/core/accounts/account-structure
- **[R10] Solana — RPC minimum account balance:** https://solana.com/docs/rpc/http/getminimumbalanceforrentexemption
- **[R11] MagicBlock — REDLINE benchmarking:** https://github.com/magicblock-labs/redline
- **[R12] MagicBlock — Documentation index:** https://docs.magicblock.gg/llms.txt

For coding agents, review official development guidance and install the MagicBlock developer skill if the local agent supports it. Pin versions and review generated code; a skill does not replace tests or security review.

```bash
npx skills add magicblock-labs/magicblock-dev-skill
```

---

**Implementation priority:** prove the smallest safe end-to-end flow first: two self-funded players join the same procedurally generated world, modify distinct or shared chunks, settle inventory, lock the world, persist the terrain to Solana, close ER accounts and restore the exact world from Solana. Then demonstrate the same invariants under a 100-player workload. All economy and mainnet launch work depends on this foundation.
