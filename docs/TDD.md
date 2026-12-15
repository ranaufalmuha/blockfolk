# TDD — Technical Design Document

**Version:** 0.1.0 — proposed implementation baseline  
**Date:** 15 December 2026  
**Status:** Pre-production; feasibility gates not yet executed  
**Product specification:** [GDG.md](./GDG.md), v0.2.0  
**Game title:** Blockfolk  
**Working currency:** `$LOCK` (placeholder)  
**Architecture:** Rust-first • Bevy • Pinocchio • Solana • MagicBlock

## Table of contents

1. [Purpose and precedence](#1-purpose-and-precedence)
2. [Arctis Architecture — applicable skills](#2-arctis-architecture--applicable-skills)
3. [Technology stack and compatibility](#3-technology-stack-and-compatibility)
4. [System architecture](#4-system-architecture)
5. [Cargo workspace and repository layout](#5-cargo-workspace-and-repository-layout)
6. [Bevy feature ownership and contracts](#6-bevy-feature-ownership-and-contracts)
7. [Bevy lifecycle, schedules and rendering](#7-bevy-lifecycle-schedules-and-rendering)
8. [Shared deterministic core and protocol](#8-shared-deterministic-core-and-protocol)
9. [On-chain program architecture](#9-on-chain-program-architecture)
10. [Authoritative block actions and concurrency](#10-authoritative-block-actions-and-concurrency)
11. [Client networking, wallet and session keys](#11-client-networking-wallet-and-session-keys)
12. [World and Ephemeral Account lifecycle](#12-world-and-ephemeral-account-lifecycle)
13. [Player-funded infrastructure and cost model](#13-player-funded-infrastructure-and-cost-model)
14. [Durable world snapshots and settlement protocol](#14-durable-world-snapshots-and-settlement-protocol)
15. [Inventory, items and economic consistency](#15-inventory-items-and-economic-consistency)
16. [World Lock, ownership and marketplace](#16-world-lock-ownership-and-marketplace)
17. [Security requirements](#17-security-requirements)
18. [Build, deployment and operational model](#18-build-deployment-and-operational-model)
19. [Testing and validation — Arctis-aligned](#19-testing-and-validation--arctis-aligned)
20. [Implementation phases](#20-implementation-phases)
21. [Open technical decisions and known risks](#21-open-technical-decisions-and-known-risks)
22. [References and agent handoff](#22-references-and-agent-handoff)

## 1. Purpose and precedence

Dokumen ini menentukan cara mengimplementasikan multiplayer sandbox 2D yang telah didefinisikan di GDG. Audience utama adalah developer dan coding agent (Codex/Claude Code). GDG menentukan perilaku produk; TDD menentukan batas modul, authority, protocol, lifecycle, persistence, security dan verification. [ROADMAP.md](./ROADMAP.md) memecah requirement menjadi task; [AGENTS.md](../AGENTS.md) merangkum aturan kerja agent.

**Precedence:** GDG (v0.2.0) owns product behavior and player cost; TDD owns technical implementation and validation; ROADMAP orders work and records evidence; AGENTS defines agent workflow. If an unresolved conflict affects product behavior or player cost, stop and get an owner decision; do not substitute silently.

**Technical supersession:** bagian GDG lama yang menyebut Phaser, React, TypeScript game logic, Anchor, Anchor IDL atau Anchor build tidak lagi menjadi pilihan implementasi. Gunakan Bevy, Pinocchio dan shared Rust core di TDD ini. TypeScript hanya adapter browser opsional. GDG v0.2.0 sudah menyelaraskan referensi stack. Jika perbedaan menyangkut perilaku produk atau biaya player (bukan pilihan teknis tersebut), jangan diam-diam mengganti GDG; catat dan minta keputusan pemilik project.

### 1.1 Requirement status

- **REQUIRED** — constraint produk/arsitektur yang telah disepakati.
- **PROPOSED** — detail teknis awal yang dipilih untuk mengurangi kompleksitas, dapat direvisi berdasarkan evidence.
- **GATE** — asumsi yang wajib dibuktikan sebelum fitur lanjut atau production release.
- **TBD** — belum diputuskan; jangan menafsirkan angka contoh sebagai konfigurasi production.

### 1.2 Non-negotiable constraints

| ID | Requirement |
| --- | --- |
| R01 | World 100 × 60 tile positions; maksimum 100 active players per world. |
| R02 | Chunk 8 × 8, maksimum 104 chunks; foreground + background; `u16` tile IDs sebagai baseline. |
| R03 | World berdasarkan nama, generation ID dan generator version; unlocked world disposable dan dapat berganti seed setelah close. |
| R04 | Active world authority berada di MagicBlock; persistent terrain, inventory, ownership dan economic state berada di Solana. |
| R05 | Tidak ada database atau object storage off-chain sebagai authoritative game state; hash tanpa payload tidak cukup. |
| R06 | Tidak ada developer-funded player transaction, storage, delegation atau settlement. |
| R07 | Dirt, rock, lava merupakan renewable common resources; tidak ada mint token karena bermain. |
| R08 | World Lock adalah mekanisme ownership; fixed-supply SPL token merupakan unit perdagangan game; biaya protokol tetap menggunakan SOL. |
| R09 | Web browser adalah target produk pertama; native desktop target development dan kemungkinan distribusi berikutnya. |
| R10 | Jangan membuka ekonomi bernilai nyata sebelum settlement, security, cost dan load gates lulus. |

Non-goals MVP: combat kompleks, MMO open world tunggal, guild, NFT land standard, governance, staking yield, dedicated conventional game server, ratusan recipes, native mobile release, off-chain authoritative indexer. Aset visual harus original atau berlisensi; jangan menyalin aset Growtopia.

## 2. Arctis Architecture — applicable skills

Reference: [ranaufalmuha/arctis-skills](https://github.com/ranaufalmuha/arctis-skills), branch `main`, dibaca 15 Desember 2026. Tidak ada commit hash terverifikasi dalam sesi ini; pin revision saat repository diinisialisasi. Skill dibaca dari sumber publik, bukan dijalankan sebagai plugin lokal.

| Skill | Scope project | Application |
| --- | --- | --- |
| `game` | Bevy client | Gunakan Bevy adapter, ownership, lifecycle, assets, multiplayer, testing dan enforcement. |
| `monorepo` | Cargo workspace dan shared crates | Koordinasi build targets, shared contracts dan checks per package. |
| `frontend` | Hanya jika ada web shell UI terpisah | Pilih adapter sesuai framework nyata; tidak berlaku pada Bevy WASM hanya karena target browser. |
| `backend` | Tidak ada TypeScript HTTP service dalam MVP | Tidak memaksakan API/service/repository folders ke Pinocchio. |

Arctis mengatur ownership dan dependency direction, bukan memilih Cargo maupun menentukan format smart contract. Struktur Pinocchio dan `game-core` berikut merupakan keputusan project sendiri, bukan klaim adapter Pinocchio resmi dari Arctis.

### 2.1 Architecture record

| Logical area | Physical root | Responsibility |
| --- | --- | --- |
| Composition | `apps/game/src/composition/` | App construction, plugin registration, transitions, cross-feature orchestration. |
| Features | `apps/game/src/features/<name>/` | Gameplay capabilities beserta read model, rules lokal, presentation dan adapter yang dimiliki. |
| Shared | `apps/game/src/shared/` | Primitives yang benar-benar independen dari feature. |
| Feature assets | `apps/game/assets/<asset_type>/features/<name>/` | Aset dengan owner eksplisit. |
| Shared assets | `apps/game/assets/<asset_type>/shared/` | Aset lintas feature yang tidak membawa feature behavior. |
| Shared protocol/core | `crates/game-protocol`, `crates/game-core` | Interface wire dan deterministic rules untuk dua build target nyata. |
| Authority program | `programs/game/` | Program Solana SBF; bukan Bevy runtime. |

Gunakan Rust native module privacy; public contracts tidak mengekspor implementasi. Feature plugin merupakan installation surface terpisah. Tidak ada larangan total cross-feature dependency untuk game: contract edge yang dideklarasikan dan acyclic diperbolehkan. Jangan menggunakan ECS query, event bus, mutable resource atau asset reference untuk menyembunyikan pelanggaran ownership.

Buat folder hanya saat file pertama benar-benar dibutuhkan. Pohon di bawah merupakan placement guide, bukan instruksi scaffold kosong. Jangan memecah crate hanya untuk mengikuti diagram. Arctis mengizinkan colocated Rust unit tests dan Cargo integration tests; jangan memaksakan aturan tests-outside-src dari skill web.

## 3. Technology stack and compatibility

| Layer | Selected technology | Status |
| --- | --- | --- |
| Language / package manager | Rust / Cargo workspace | REQUIRED |
| Engine | Bevy, kandidat 0.20.x | Selected; exact version GATE |
| Client UI | Bevy UI | Selected |
| Graphics | wgpu native; WebGL2 browser baseline | PROPOSED; browser smoke test |
| Web build | `wasm32-unknown-unknown`, wasm-bindgen, Trunk atau equivalent minimal bundler | PROPOSED |
| Tile rendering | Bevy tilemap facilities (verify API on pinned version) | PROPOSED |
| Physics | Custom integer/fixed-point AABB tile collision | PROPOSED |
| Smart contract | Pinocchio + Solana SBF build tools | REQUIRED |
| MagicBlock program SDK | `ephemeral-rollups-pinocchio` | Selected; compatible version GATE |
| Token | SPL Token, `pinocchio-token` or compatible CPI package | Selected |
| Native client | `solana-client` or compatible modular crates, `magic-resolver` candidate | GATE |
| Browser client | WASM-compatible RPC/PubSub and wallet adapter; candidates `wasm_client_solana`, `wallet_standard_browser` | GATE |
| Browser fallback | Thin TypeScript bridge using supported official Solana/MagicBlock SDK + wasm-bindgen | Only if Rust route fails |
| Wire format | Explicit little-endian binary schema | PROPOSED |
| Program tests | LiteSVM and/or Mollusk; actual MagicBlock validator integration separately | PROPOSED |
| Load | REDLINE and custom Rust workload | PROPOSED |
| Hosting | Static frontend; RPC and ER endpoints | PROPOSED |

No Anchor or Anchor client/IDL dependency. No Phaser, React, Redux, NestJS, Socket.IO, PostgreSQL, Redis, Firebase or Kubernetes required. Do not select library versions by copying examples from an unpinned release. Pin Bevy, host Rust, SBF toolchain, Pinocchio, MagicBlock SDK, deployed program IDs, validator release and WASM packages after matrix test. Host Rust and SBF toolchains may require different versions. Cargo lockfile is generated by Cargo; review changes.

MagicBlock's public SDK has Pinocchio integration for ephemeral account CPI and intent bundles [M1][M2]. Presence of a crate does not establish compatibility of all CPI helpers with a specific validator or browser runtime. Session signing, sponsor funding, authenticated persistence and finalization require independent end-to-end proofs.

## 4. System architecture

```mermaid
flowchart TD
  U[Bevy native or WASM client] --> C[Client transport and wallet adapter]
  C -->|Signed gameplay intents| E[MagicBlock ER: Pinocchio game program]
  E -->|Authoritative account updates| C
  C -->|Base transactions and finalized reads| S[Solana base layer]
  E -->|Authenticated commitment and settlement| S
  S -->|Finalized snapshot payload and economy| E
  S --- D[World metadata, snapshot pages, inventories, SPL token, listings]
  E --- A[Active world headers, ephemeral chunks, sessions, pending state]
```

Bevy and the deployed program share pure deterministic rules but never share mutable memory. Bevy predicts locally and displays observations; the program accepts/rejects actions. RPC/WS and wallet adapters are replaceable transport, not gameplay authority. A local preview is not a second multiplayer authority.

A static browser app may use caches in memory, telemetry and optional read-only indexes. Losing them cannot destroy authoritative game data. Static asset CDN is acceptable; no world snapshot bytes stored only on CDN. An optional keeper may submit authorized transactions but cannot decide gameplay outcome or fund obligations from developer treasury.

**Trust model:** ER-local accepted actions are not equivalent to Solana finality. The application inherits the actual ER validator/delegation trust and availability model. No claim of trustlessness, instant L1 finality or guaranteed recoverability of uncommitted ephemeral changes. Prove what the deployed validator can recover before valuable gameplay is enabled.

## 5. Cargo workspace and repository layout

```text
repository/
├── docs/
│   ├── GDG.md
│   ├── TDD.md
│   └── ROADMAP.md
├── AGENTS.md
├── README.md
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
├── apps/
│   └── game/
│       ├── Cargo.toml
│       ├── src/
│       │   ├── main.rs
│       │   ├── lib.rs            # only if app construction reused by tests
│       │   ├── composition/
│       │   │   ├── mod.rs
│       │   │   ├── app.rs
│       │   │   └── world_flow.rs
│       │   ├── features/
│       │   │   ├── mod.rs
│       │   │   ├── world/
│       │   │   │   ├── mod.rs
│       │   │   │   ├── plugin.rs
│       │   │   │   ├── contracts.rs
│       │   │   │   ├── gameplay/
│       │   │   │   ├── presentation/
│       │   │   │   └── infrastructure/
│       │   │   ├── player/
│       │   │   ├── inventory/
│       │   │   ├── ownership/
│       │   │   ├── wallet/
│       │   │   └── trading/       # only when implemented
│       │   └── shared/
│       ├── assets/
│       │   ├── textures/features/world/
│       │   ├── textures/features/player/
│       │   ├── textures/features/inventory/
│       │   ├── fonts/shared/
│       │   └── audio/features/world/
│       └── tests/
├── crates/
│   ├── game-core/                 # deterministic rules (no Bevy, no RPC)
│   ├── game-protocol/             # versioned wire schemas, types, addresses
│   └── game-client/               # RPC, wallet, routing, signer and subscriptions
├── programs/
│   └── game/
│       ├── Cargo.toml
│       ├── src/
│       │   ├── lib.rs
│       │   ├── entrypoint.rs
│       │   ├── processor.rs
│       │   ├── validation.rs
│       │   ├── state/
│       │   └── instructions/
│       └── tests/
├── tools/
│   └── load-test/                 # separate non-shipping Rust binary
├── web/                          # static launcher/build config only if needed
└── scripts/                      # reproducible build/deploy helpers
```

Use native Rust snake_case for module filenames. Feature folders need not all contain gameplay/presentation/infrastructure subdivisions; a small feature can have `mod.rs`, `plugin.rs`, `contracts.rs` and a few implementation files. Do not introduce global systems, managers, UI, repositories or services directories that obscure feature ownership. A native platform entrypoint may differ from web bootstrap without splitting game rules.

### 5.1 Workspace dependency graph

```mermaid
flowchart TD
  APP[apps/game] --> CORE[game-core]
  APP --> PROTO[game-protocol]
  APP --> CLIENT[game-client]
  CLIENT --> PROTO
  PROGRAM[programs/game] --> CORE
  PROGRAM --> PROTO
  TOOLS[tools/load-test] --> CLIENT
  TOOLS --> PROTO
  CORE --> PROTO
```

`game-protocol` is a leaf of project crates; no dependency on game-core or engine. `game-core` may use stable protocol types. Client transport and SBF program may not depend on Bevy or on each other. Program features do not pull Tokio, filesystem, wgpu or browser APIs. No cyclic crate dependency. Use target-specific Cargo dependencies and feature flags; build selected packages separately if target/toolchain incompatibilities require it. Start with one Pinocchio program; split only on demonstrated security/deployment boundary.

## 6. Bevy feature ownership and contracts

The following symbols are design names, not claims about existing code. Read-only projections are feature-owned; only designated systems write them. Actual economic state is written by Pinocchio, never Bevy.

| Feature | Owned behavior and local state | Public contract examples | Designated writer |
| --- | --- | --- | --- |
| `wallet` | Connect, user approval, session credential lifecycle, funding quotes | `WalletStatus`, `AuthorizeSession`, `FundingQuote` | Wallet auth systems; signer secrets held by adapter |
| `world` | Join/leave requests, chunk read model, tile rendering, break/place and snapshot status | `WorldView`, `TileQuery`, `WorldIntent`, `WorldEntered`, `WorldExited` | World reconciliation systems |
| `player` | Input, predicted avatar position, remote player replicas and camera | `MovementIntent`, `PlayerObservation`, `PlayerLocation` | Prediction/reconciliation systems |
| `inventory` | Item stacks projection, selected hotbar slot, pending/settled views | `InventoryView`, `SelectSlot`, `SelectedItem` | Inventory reconciliation and selection systems |
| `ownership` | Claim, permission, world sale lifecycle and presentation | `OwnershipIntent`, `OwnershipView` | Ownership reconciliation systems |
| `trading` | Listing/purchase/cancel intent, finalized market read model | `TradeIntent`, `TradeView` | Trading reconciliation systems |

Farming initially belongs to `world` (plant placement and harvest) and authoritative inventory transitions in core/program. Introduce a separate farming feature only when it needs independent state and lifecycle. Chat, if later added, owns bounded message history and moderation rules; no chat archive guarantee. A multi-feature HUD and menu flow are composition-owned; item slot widgets remain inventory presentation. Reusable generic visual controls may move to shared when there are actual consumers.

### 6.1 Declared cross-feature edges

| Consumer | Provider contract | Purpose |
| --- | --- | --- |
| player | world `TileQuery` / immutable observation | Collision prediction from known terrain. |
| ownership | world `WorldView` | Claim or permission UI tied to current world. |
| trading | inventory `InventoryView` | Show available settled quantities. |
| composition | All installed feature entrypoints and public contracts | Route inputs and transitions; coordinate wallet/world/player/inventory lifecycle. |

World does not import player or inventory internals for break/place. Composition reads public contracts, passes selected item and player intent to world, and the authority determines actual validity. Inventory consumes accepted deltas via its own adapter/public update interface, not world private fields. Feature-to-feature notifications must be explicitly declared if added; do not make world↔player or world↔inventory cyclic. No universal event bus granting arbitrary access.

```text
feature/mod.rs       -> deliberate exports of plugin and contracts only
feature/plugin.rs    -> installs own systems, resources and schedule ordering
feature/contracts.rs -> stable command/observation types; no UI or adapter imports
feature/gameplay/    -> own behavior, shared/core, declared public contracts
feature/presentation/ -> reads observations, emits intents
feature/infrastructure/ -> encodes/decodes requests, routes responses, owns subscriptions
```

Rust visibility protects code-level boundaries; ECS resource mutation and runtime edges still require review. Do not expose public mutable collections or broad `pub use` preludes. `shared` never imports feature/composition; do not put inventory or movement rules there to bypass dependencies. `game-client` exposes transport primitives; feature infrastructure owns feature-specific mapping and lifetime.

## 7. Bevy lifecycle, schedules and rendering

### 7.1 State flow (proposed)

```mermaid
stateDiagram-v2
  [*] --> Boot
  Boot --> Menu: assets ready
  Menu --> Connecting: choose wallet/world
  Connecting --> Joining: session funded
  Joining --> InWorld: admission and snapshot validated
  Joining --> Menu: rejected or canceled
  InWorld --> Reconnecting: connection lost
  Reconnecting --> InWorld: resync succeeds
  Reconnecting --> Leaving: lease expired or user exits
  InWorld --> Leaving: user intent
  Leaving --> Menu: local teardown / pending settlement visible
```

Application lifetime: immutable config, asset handles, transport factory. Wallet lifetime: connection and scoped signer, clear/revoke on logout. Session lifetime: admission lease, epoch, nonce, outstanding requests. World lifetime: chunk replicas, tile render entities, remote players and subscriptions. Entity lifetime: avatar sprites, animation, interpolation state. Do not store old world state in global resource beyond its defined lifetime.

On world exit, stop input submission; resolve or label pending actions; unsubscribe; cancel tasks; despawn owned entities; clear prediction queues; ignore stale messages tagged with old session/generation/epoch. Local teardown is independent of on-chain settlement, which remains visible and recoverable. Repeat enter/exit/reconnect tests. Do not let a network callback write ECS state directly from background thread; deliver typed messages to feature owner systems.

### 7.2 Timing and scheduling

| Work | Initial schedule / clock | Rule |
| --- | --- | --- |
| Input sampling | Per render/update | Collect intent; do not write authoritative state. |
| Incoming updates | Before reconciliation | Decode, identify epoch and freshness. |
| Local simulation | Fixed timestep, target 60 Hz | Predict with shared fixed-point math. |
| Outbound movement | Target 10 Hz | Bounded intent sequence; validated simulation steps. |
| Block intents | Up to 4/s/player | Program-enforced cooldown; actual cap TBD. |
| Remote interpolation | Frame update | Render confirmed snapshots with buffer. |
| Rendering/UI | Frame update | Observe projections; no writes to simulation except own UI state. |

Use version-appropriate Bevy schedules and state conditions. Explicit system ordering only where required: incoming state → reconciliation → simulation → presentation; account for deferred commands. Rendering pause or tab throttling must not stop on-chain clock or allow speed hacks. On resume resync instead of simulating unlimited missed time. No synchronous RPC in render loop.

### 7.3 Rendering and assets

Tile coordinates remain gameplay data; render transforms convert to pixels/meters. Proposed 32px base tile size is visual only, not a wire constant. Use texture atlases, chunk-local meshes/tilemaps, nearest filtering for pixel art, and camera culling. Update dirty chunk geometry rather than rebuilding entire world every block. Use Bevy's pinned native tilemap APIs where feasible; benchmark before custom rendering. Do not create a physics entity for every static background tile if a grid query suffices.

Asset paths/handles and packaged paths must stay valid across native/web. Composition owns assembled scenes only if actual scene format is used. Keep imported licensed vendor content identifiable. Keep source-only art and build artifacts separate from runtime; do not hand-edit binary assets. UI supports keyboard/mouse first, optional touch after testing. No requirement to use web UI styling skills for Bevy UI.

## 8. Shared deterministic core and protocol

`game-core` contains pure rules for terrain generation, movement/collision, tile interactions, inventory arithmetic and recipe validation. This is a project-specific choice because browser/native/SBF must agree, not a generic Arctis requirement. Compile with minimal dependencies and SBF-compatible subset; use `no_std` where practical. Do not import Bevy, Pinocchio account views, RPC or wallet types into core. Side effects and account authorization remain at program boundary.

`game-protocol` owns stable constants, wire types, error codes, seed formulas and explicit encode/decode. Account layouts and instruction schemas should have golden bytes tested by client and program. Avoid unstable Rust enum layout, `usize`, floating-point data, unbounded allocations and implicit platform alignment. Use little-endian fixed integers; length-prefix variable fields; reject unknown schema versions and trailing bytes unless explicitly supported. No transmute of arbitrary untrusted bytes. Zero-copy only with proved alignment, length, validity and alias rules; byte slicing is acceptable.

### 8.1 Initial world constants

```rust
// Proposed protocol constants; exact types verified on SBF build.
pub const WORLD_WIDTH: u16 = 100;
pub const WORLD_HEIGHT: u16 = 60;
pub const CHUNK_SIDE: u16 = 8;
pub const CHUNKS_X: u16 = 13;
pub const CHUNKS_Y: u16 = 8;
pub const MAX_PLAYERS: u8 = 100;
pub const TILE_AIR: u16 = 0;
```

Tile ID registry is versioned. Initial proposed IDs: AIR=0, DIRT=1, ROCK=2, LAVA=3, protected boundary=4. Exact spawn, protection and item mappings follow GDG and game balance decisions. Air/boundary do not generate tradeable drops. Keep tiles, items and recipe IDs stable after release; migrations must not repurpose old identifiers.

### 8.2 Generation and chunking

Canonical world name proposed uppercase ASCII `[A-Z0-9]{1,24}`; normalization rules including whitespace explicit and identical for all clients; program validates canonical bytes. Name identity = SHA-256(domain tag + canonical name). Seed = SHA-256(terrain domain tag + name hash + unique generation ID LE + generator version LE). Use fixed-width fields and versioned byte encoding to prevent ambiguity. Program assigns lifecycle ID; clients cannot choose a favorable seed for rare drops. Prototype deterministic hash-based coordinate sampling with integer thresholds and protected spawn. No valuable randomly generated resources in base terrain.

Unlocked world name may generate again with a different lifecycle/seed after safe cleanup. Do not rely on slot alone for uniqueness; include a nonce/fencing strategy. Locked world freezes seed/version and persists changes. Canonical name remains same independent of generation. A fresh seed is a common-material source, not a new token faucet.

For tile `(x,y)` validate bounds first; `cx=x/8`, `cy=y/8`, `index=(y%8)*8+x%8`. Valid edge chunks have padded cells that cannot be interacted with. Terrain source order: current active chunk → finalized snapshot for locked world → deterministic generator. An absent account is only a generated chunk after its absence is reliably established; a failed RPC is not evidence of absence. First edit initializes chunk from authoritative rules, never from untrusted client terrain.

### 8.3 Movement and collision

Proposed fixed-point positions (e.g. 1 tile = 1024 units) using checked integer arithmetic; exact acceleration, gravity, jump and caps TBD by tests. X/Y swept axis or bounded substeps, static solid foreground grid, protected world bounds. Client sends inputs and monotonic sequence, not a trusted new position. Authority determines time budget from supported ER clock and last accepted tick; reject impossible speed, excessive catch-up, reach violations and stale epochs. Do not accept client timestamp as authority. Shared deterministic math helps parity but clock, snapshot order and collision input availability still matter.

Cross-chunk collision requires relevant neighboring chunk reads; pass canonical accounts and validate no omission of a modified neighbor. Do not use global writable tile map. Use bounded step count to cap CU. No player-player blocking for MVP (proposal to reduce contention); player/world collisions remain authoritative. If physics consumes a stale view locally, reconcile accepted state and replay remaining unacknowledged input.

## 9. On-chain program architecture

One Pinocchio program is deployed to Solana and executed through supported MagicBlock routing. Instructions operate on explicit accounts, never on a global database. The program owns authorization, rules, transitions and canonical receipts. Use separate instruction modules by capability; `processor` parses opcode and dispatches, `validation` contains small reusable checked helpers, `state` owns validated storage access, and `game-core` computes rules. No Bevy runtime on SBF. Avoid a universal mutable state object or copying all account data into heap structures.

### 9.1 Suggested module placement

```text
programs/game/src/
  lib.rs
  entrypoint.rs
  processor.rs
  validation.rs
  state/
    world.rs
    chunk.rs
    player.rs
    inventory.rs
    settlement.rs
    market.rs
  instructions/
    world/          # bootstrap, activate, initialize_chunk, lock, close
    player/         # profile, authorize, admit, movement, exit
    blocks/         # break, place, later plant/harvest
    settlement/     # begin, stage, commit, finalize, recover
    trading/        # list, buy, cancel, transfer world
```

This layout is proposed for our program, not required by Arctis. Create a flat module first if small. Cross-module transitions should use validated state APIs and shared rules rather than unchecked mutable bytes. Do not copy Anchor account constraints or macros into Pinocchio. Use the actual pinned entrypoint and CPI APIs [P1][M2].

### 9.2 Instruction protocol

Proposed wire envelope: `protocol_version: u8 | opcode: u8 | fixed/length-bounded fields`. Opcodes are explicit constants, never inferred from Rust enum ordinal. Each instruction documents ordered account roles, signer/writable requirements, expected owners and allowed aliases. For variable chunk reads, supply a bounded set in canonical order, with duplicate detection. Stable public error codes allow clients to recover without parsing logs. Unknown opcodes, invalid flags, invalid lengths, invalid UTF-8/ASCII, overflows and unexpected accounts fail safely.

| Group | Proposed instructions | Placement |
| --- | --- | --- |
| Config | initialize_config, update_config | L1; admin authority restricted |
| Identity | create_profile, initialize_inventory, authorize_session, revoke_session | L1 or supported ER transition |
| World | bootstrap_world, activate_locked_world, init_chunk, join_world, leave_world, expire_lease | ER + required L1 setup |
| Gameplay | move_player, break_block, place_block | ER |
| Farming | plant, harvest, craft | ER; later gate |
| Ownership | begin_lock, finalize_lock, update_permission, transfer_world, release_world | coordinated ER/L1 |
| Persistence | begin_checkpoint, stage_page, schedule_commit, finalize_checkpoint, recover_checkpoint | coordinated ER/L1 |
| Inventory | settle_inventory, release_inventory_lease | coordinated ER/L1 |
| Storage | close_chunk, close_session, refund_funding, close_world | ER + any required L1 finalization |
| Trading | list_item, buy_item, cancel_listing, list_world, buy_world | L1; settled assets only |

Names are proposed, not exact MagicBlock SDK methods. Account creation, delegation callback, commit and undelegation use the supported SDK flows; reject forged callbacks and wrong execution context. Avoid copying SDK code from Anchor tutorials without adapting to actual Pinocchio API.

### 9.3 Account model and ownership

| Account | Storage | Writer / purpose | Lifecycle |
| --- | --- | --- | --- |
| GameConfig | L1 | Admin initializes/configures; normal gameplay reads only | App |
| WorldRecord | L1 | Canonical locked name, owner, seed, generator version, manifest, permission epoch | Durable |
| ActiveWorld | ER; L1 fence if necessary | Active lifecycle and admission policy, canonical route | Active generation |
| AdmissionRegistry / Slot | ER | Admission and expiry only; cap 100 | Session/world |
| WorldChunk | ER-local | Tile action instructions, initialized from canonical source | Active generation |
| PlayerProfile | L1 | Wallet identity and profile | Durable |
| PlayerSession | ER-local | Validated movement, sequence, lease and session scope | Session |
| PlayerInventory | L1; delegated where needed | Inventory transitions and settlement; never concurrent L1+ER writes | Durable |
| PendingReceipt / SettlementRecord | Persistent as required | Binds economic effects to generation, epoch, nonce | Until safely consumed |
| SnapshotManifest | L1 | Pointer to last finalized snapshot set, page hashes and epoch | Locked world |
| SnapshotPage | L1; delegated/committed via supported mechanism | Program-produced terrain bytes | Locked world/staging |
| WorldPermission | L1 or authenticated active projection | Owner-authorized roles with epoch | Locked world |
| FundingRecord / sponsor vault | ER or L1 as supported | Funder, authorized spending caps, refund entitlement | Account/session |
| WorldLockVault | L1 if escrow chosen | Canonical SPL token deposit and rights | Locked world |
| MarketListing | L1 | Escrow/reservation of settled items or world | Until filled/canceled |

A state account has explicit owner/program identity, schema version, initialized status, canonical PDA and length. For delegated accounts, check actual ownership/routing semantics in the pinned SDK; naive checks of pre-delegation owner may be wrong. Never trust a client-supplied PDA bump or account size. An account required but absent cannot silently be treated as empty unless canonical absence is verified by the program flow.

### 9.4 PDA namespace (proposed)

Use bytes not string interpolation. Seed field sizes fixed and documented; `H(name)` is the 32-byte canonical world identity hash from §8.

```text
config             = ["config"]
world_record       = ["world", H(name)]
active_world       = ["active", H(name), generation_id_le]
chunk              = ["chunk", active_world_key, cx_le, cy_le]
admission_slot     = ["slot", active_world_key, index_u8]
profile            = ["player", wallet]
inventory          = ["inventory", wallet]
session            = ["session", wallet, session_nonce_le]
manifest           = ["manifest", world_record_key]
snapshot_page      = ["page", world_record_key, bank_u8, page_index_le]
permission         = ["perm", world_record_key, member_wallet]
settlement         = ["settle", active_world_key, epoch_le]
listing            = ["listing", seller_wallet, listing_nonce_le]
```

The actual active-world and ephemeral account derivation must follow supported MagicBlock create/close API; this namespace is a logical address plan until the CPI spike confirms it. Use a discoverable canonical active-world locator keyed by name, not merely a generation-specific address the next client cannot discover. Initial MVP pins one ER route. If a durable routing/fence record is necessary, the initiating user funds it. Cross-ER migration is out of MVP until on-chain exclusivity is proven.

### 9.5 Chunk wire layout candidate

320-byte data estimate used by GDG remains a planning target. An explicit candidate for terrain-only chunk is below. Funder rights are recorded separately using protocol sponsor metadata or a canonical funding record; the 64-byte header cannot store both 32-byte world and 32-byte funder plus other fields.

| Offset | Bytes | Field |
| ---: | ---: | --- |
| 0 | 1 | Account type discriminator |
| 1 | 1 | Schema version |
| 2 | 1 | Flags (dirty, initialized; reserved bits rejected) |
| 3 | 1 | Reserved, zero |
| 4 | 32 | ActiveWorld address |
| 36 | 8 | Generation ID, LE |
| 44 | 8 | Chunk revision, LE |
| 52 | 2 | Chunk X, LE |
| 54 | 2 | Chunk Y, LE |
| 56 | 8 | Last mutation epoch, LE |
| 64 | 128 | Foreground `[u16;64]`, LE |
| 192 | 128 | Background `[u16;64]`, LE |

Total 320 bytes. This excludes separate funding records, crops, block durability, object metadata and authorization overhead. If fields are added, update schema and cost quote. The layout is not a `repr(C)` cast specification; decode by offset and use checked writes. Unit-test every offset, endianness and invalid length. Avoid per-block stored owner/seed when derivable from validated parent. Snapshot serialization can use different compact encoding.

### 9.6 Player/session and inventory fields

PlayerSession candidate fields: wallet, scoped signer, current active world, slot index, generation, authority epoch, session nonce, expiration, last accepted sequence/tick, position/velocity in fixed units, cooldown state. Position is separate from durable inventory. Session cannot transfer tokens or world ownership. Each inventory account holds stable item IDs and checked quantities, capacity, lease owner/generation, last applied receipt nonce and status. Baseline 512 bytes is only a cost assumption. Prefer bounded fixed slots for MVP; no unbounded vector growth without payer consent. Empty stack has canonical zero encoding. Durable account revisions increase monotonically; old snapshots cannot overwrite newer settled inventory.

## 10. Authoritative block actions and concurrency

### 10.1 Break / place atomicity within ER

`break_block` checks active session, signer, epoch, permission, reach, cooldown, layer, canonical chunk, expected tile revision/type, breakable definition, inventory capacity and funding reserve. Apply removal and credit in the same ER transaction. `place_block` additionally checks supported item, nonzero inventory, target occupancy, protected area and player collision policy; debit and place atomically. Reject entire transition on failure. Same-block races must yield at most one successful item credit per tile instance. Do not credit optimistic UI state as spendable.

For MVP collision of placements against other players, avoid scanning all 100 player accounts per action. Define a safe rule (e.g. allow non-solid decorations, forbid placement around own collider, resolve other-player overlap by deterministic recovery) and test it; do not silently advertise full anti-trapping protection until specified. Block health may be omitted in prototype (single-hit common blocks). If multi-hit state is introduced, store canonical HP and allocate only necessary data; rewards occur at successful destruction, not every hit.

### 10.2 Writable set design

| Account | Movement | Break/place | Join/leave | Checkpoint |
| --- | --- | --- | --- | --- |
| GameConfig | R | R | R | R |
| ActiveWorld / permission epoch | R | R | R/W | W/fence |
| Chunk(s) | R | W target; R neighbors as needed | — | R or frozen copy |
| PlayerSession | W | R/W | W | R/fenced |
| PlayerInventory | — | W | R/W if lease transition | W/settle when needed |
| AdmissionRegistry | — | — | W | R/fence |
| Snapshot staging | — | — | — | W |

Fee payer, sponsor and reserve accounts may also create conflicts. Use independent self-funded payers where possible; ordinary edits do not mutate a global fee counter, world stats, admission registry or shared treasury. Read-vs-write conflicts matter too. Multiple actions on same chunk serialize; different chunks are independent only if all accessed writable/read accounts permit it. 8×8 does not guarantee 104 parallel workers or 100 successful actions in one instant.

Join capacity is authoritative: a bounded registry or leased slots, maximum 100 valid admissions, at most one per wallet/session and one inventory lease. Serial admission is acceptable because it is not the hot path. The 101st distinct active join fails. Lease expiry and reconnect must not create an extra active slot. Test concurrent double admission and expiry races.

### 10.3 Network workload

Baseline unbatched peak: 100×10 movement + 100×4 block = 1,400 tx/s/world. Burst 3,000 submitted tx/s is a stress target, not a capacity claim. Test dispersed and hotspot distribution, same tile, boundary crossing, new chunk creation, simultaneous joins and checkpoint under load. Track confirmed successful instructions vs rejected intents, retries and submitted rate separately. Measure p50/p95/p99 end-to-end accepted action latency, CPU/CU, queue depth, WebSocket lag/fan-out, bytes per second, memory, finalization and total SOL cost. Design target p95 <150ms on declared region/network at sustained load; not a protocol SLA. Do not silently drop the 100-player requirement if tests fail.

## 11. Client networking, wallet and session keys

`game-client` owns platform-neutral request/result types, address derivation, signing abstractions, instruction construction and subscription lifecycle. Feature adapters call it, not vice versa. A possible transport interface has operations `read_account`, `subscribe`, `submit`, `simulate`, `get_fee_quote`, `resolve_route`; exact async shape and trait bounds depend on WASM/native compatibility. Do not require `Send` from a browser-only future if the target cannot support it. Target-specific implementations are selected at compile time. No synchronous blocking calls in Bevy systems.

Native: test Rust RPC and MagicBlock resolver on actual target. WASM: test HTTP CORS, browser WS, wallet discovery, sign transaction, send, reconnection, background throttling and secure randomness. Candidate crates are not mandatory if maintenance or target compatibility fails. Use a minimal JS/TS bridge only for missing browser functions; Rust remains source of gameplay logic. The bridge exposes typed messages and never receives unrestricted private keys or implements authoritative rules. No need for React unless a real separate shell requires it.

### 11.1 Session authorization and wallet UX

Wallet approval required for onboarding funding, session delegation authorization, lock payment, transfers, trading/withdrawal and other economic decisions. Gameplay can use a scoped short-lived session signer. Session stores parent wallet, allowed instruction class, world/session scope, expiration, revocation and bounded spend caps. Key is not allowed to approve unrestricted SPL transfers, withdraw assets, sell world or alter refund beneficiaries. Keep secrets out of logs, URL, analytics and long-lived plaintext browser storage. Clear local signer at logout and revoke on-chain where supported. Verify native and browser signer integration with the deployed MagicBlock session mechanism; if custom session authorization needed, security review before launch.

### 11.2 Synchronization protocol

Join obtains route, current world generation, admission, authority epoch, snapshot manifest and initial inventory. Subscribe to relevant active accounts, take a coherent baseline, buffer concurrent events and reconcile by version/slot and epoch. If WebSocket drops, backoff/reconnect, re-read authoritative state and discard messages from previous epoch. Do not assume subscription is gapless or ordered globally. Track per-account revision and per-player input sequence; program rejects replayed/stale commands. A rejected action removes prediction and restores canonical tile/inventory. Resubmission uses same idempotency key and checks actual outcome before issuing a new action.

Local player prediction applies unacknowledged intents then reconciles from authoritative position and replays bounded queue. Remote avatars interpolate between confirmed samples; never use interpolated remote positions as economic authority. Rendering at 60 FPS independent of 10 Hz network. For 100 players, naive all-to-all fan-out is 100 players × 10 updates/s × 99 peers = 99,000 deliveries/s/world before block and inventory events. Measure provider subscription limits; subscribe only to necessary accounts, batch local processing, use camera/interest management if supported without weakening authority. Avoid a shared writable aggregate position account to reduce subscriptions at expense of execution contention.

## 12. World and Ephemeral Account lifecycle

```mermaid
stateDiagram-v2
  [*] --> Absent
  Absent --> UnlockedActive: user funded bootstrap
  UnlockedActive --> LockPending: claimant funds and fences
  LockPending --> LockedActive: initial save finalized
  LockPending --> UnlockedActive: verified safe abort
  LockedActive --> CheckpointPending: dirty state freeze
  CheckpointPending --> LockedActive: finalize or recover
  UnlockedActive --> Closing: empty or authorized expiry
  LockedActive --> Closing: empty or authorized expiry
  Closing --> Absent: disposable cleanup complete
  Closing --> LockedDormant: final durable save complete
  LockedDormant --> LockedActive: owner reserve funded restore
```

No background automatic contract execution: timers are conditions checked by submitted instructions. Last-player exit, inactivity or checkpoint needs a funded caller. Lifecycle transitions carry monotonic generation/epoch fences. Close only after expired/released admission, resolved inventory obligations, safe snapshot finalization where required and canonical refund routing. Recovery states may delay closure; no deletion just because client disappeared.

### 12.1 Bootstrap and lazy chunks

1. Client previews deterministic terrain at no account cost (provisional generation until program returns actual seed).
2. Initiator obtains itemized bootstrap/session quote and funds authorized payer. Program resolves unique active-world record and route; concurrent bootstrap has one winner, others join existing world without paying duplicate storage.
3. Program creates active header/admission as required. All chunks initially virtual unless restored from finalized snapshot. Do not allocate 104 chunk accounts immediately.
4. First modification creates canonical ER-local chunk using current MagicBlock helper and player-funded sponsor. Initialization is atomic or a recoverable state machine if CPI cannot combine with mutation. If racing creation, loser must not pay second deposit; transaction fee if any is still disclosed.
5. Existing chunk edits need no new chunk deposit. Modified chunk becomes dirty and increments revision. Closing refunds native sponsor according to SDK rules, not arbitrary supplied recipient.

### 12.2 Unlocked vs locked worlds

Unlocked terrain is disposable: common resource extraction may be repeated after fresh generation. Do not treat this as an exploit by itself. Valuable item placement, rare farming and economically irreversible actions must use durable or safely recoverable state; restrict these in disposable worlds until proved. Basic materials may be collected and settled subject to inventory bounds. A reset is never permission to replay a receipt or recover a spent inventory item. No automatic NPC buyback for `$LOCK`, no uncapped recipe converting abundant dirt/rock/lava into scarce assets.

Locked world persists full authoritative data required for gameplay. On reopen load finalized snapshot and seed; instantiate active chunks lazily. Last-player exit triggers final checkpoint only if dirty, not save entire world on every individual exit. Owner funds bounded lifecycle/settlement reserve; if absent or insufficient, enter read-only/settlement pending rather than consume developer funds.

## 13. Player-funded infrastructure and cost model

No developer subsidy. A MagicBlock sponsor is a protocol funding account, not necessarily developer. Use user-funded sponsor/payer with explicit consent and exact spending bounds. Distinguish refundable account capital, refundable-but-deducted delegation deposits, nonrefundable network/commit/market fees and SOL reserve still unused. Never call deposit profit. Display live cluster cost quote and funder/refund beneficiary before any operation creating costs. Developer still pays own deployment, static hosting, monitoring and any chosen service plan; those are business costs, not player fee subsidies.

| Action | Payer | Cost category |
| --- | --- | --- |
| Open app, connect wallet, read, local generate | None for player write | No on-chain write; RPC limits apply |
| Create profile and inventory | Player | L1 rent-exempt balance + transaction |
| Fund ER/session | Player | Setup, ephemeral storage, possible delegation |
| Bootstrap online world | Initiator | Active metadata/admission; any L1 route fence |
| Join existing funded world | Player if new session needed | No ordinary ER fee; storage if allocated |
| Move, break/place existing chunks | None incremental ordinary ER fee | Current policy; existing funded accounts |
| First edit of missing chunk | First modifier | Refundable ER deposit |
| Grow inventory or other account | Responsible player | Extra storage approved before growth |
| Lock world | Claimant | `$LOCK` + SOL storage + bounded settlement reserve |
| Checkpoint and restore locked world | World owner reserve | Protocol commits/delegations/storage as needed |
| Settle player's inventory / withdraw | Player reserve | Protocol + L1 fees |
| Trade | Disclosed buyer/seller | Network, storage, market fee |
| Cleanup | Preauthorized payer reserve | Required finalization cost; no developer fallback |

### 13.1 Reference calculations (not live quotes)

Use GDG illustration SOL price Rp1,025,000, ER storage `(bytes+60)×32` lamports and L1 storage reference `(bytes+128)×2,575` lamports. Read current pricing and `getMinimumBalanceForRentExemption` at runtime; simulate actual instructions. The historical rent and ER storage numbers are carried from GDG; no live rent or price RPC executed for this TDD. 1 SOL = 1,000,000,000 lamports.

```text
terrain-only active chunk = (320 + 60) * 32 = 12,160 lamports
104 chunks = 1,264,640 lamports = 0.00126464 SOL ~= Rp1,296
raw durable terrain = 100 * 60 * 2 * 2 = 24,000 bytes
3 pages x (8,000 payload + 64 header + 128 overhead) x 2,575
= 63,283,200 lamports = 0.0632832 SOL ~= Rp64,865
```

The above excludes active-world registry, payer records, permissions, crop metadata, durable manifest, staging copies, token vault, delegation and commit fees. If two snapshot banks are allocated at full raw size, terrain deposit alone doubles (~Rp129,731). For one 1,000-byte compressed payload with one page the reference deposit is 3,069,400 lamports (~Rp3,146). Compression and lazy allocation reduce capital only for actual allocated sizes; reusing already allocated pages avoids new storage deposit. Initial balance 0.01 SOL is an onboarding hypothesis, not a proven minimum.

### 13.2 Delegation fee budgeting

MagicBlock fee reference checked by their documentation on 19 Nov 2026 [M3]: nominal session fee 0.003 SOL, deducted from the delegation deposit; later commits can add nominal 0.001 SOL subject to deposit cap. Without a delegated fee payer, ordinary commits have a cap of 10, while final commit-and-undelegate remains possible. With configured delegated payer and validator-specific fee vault, extra live fee starts at commit 26 at 0.001 SOL per committed account in documented deployment. Base actions and callbacks can have separate costs. Deposit sizing may use a legacy protocol rate distinct from ordinary Solana storage. Some refunds can go to the validator if the destination wallet would remain below required minimum. Do not conflate zero ordinary ER fees with free settlement.

Avoid delegation per movement, per block, or per visitor. Snapshot page granularity reduces number of persistent accounts to delegate, but must be benchmarked against actual commit size, frequency, staging and inventory coupling. Maintain per-account commit counters; reserve worst-case finalization costs before accepting durable economic actions. Settle only dirty data within budget. Requote before changing pricing policy. Use arithmetic in lamports with checked u64/u128, not floating currency conversions in the program.

### 13.3 Sponsor/refund and offline cleanup — GATE

First modifier's SOL is refundable after safe close, not necessarily when that player exits. Native sponsor semantics must be proven with two users and an offline funder; if a shared sponsor vault is required, use canonical on-chain contribution records and a bounded claim path, not developer custody without audit. Program validates beneficiary, amount, authorization, generation, closure receipt and once-only claim. Users cannot close chunks still used by peers. Cannot promise refund to an arbitrary wallet if protocol does not support it.

Cleanup is triggered by user transaction, another authorized player, or permissionless caller reimbursed by bounded pre-funded reserve under verified rules. No magical timer, no developer payer. If no caller or insufficient reserve, state remains pending and deposits remain held; surface recovery/funding instructions. Before enabling production, prove offline closure/refund and cap drain attempts.

## 14. Durable world snapshots and settlement protocol

This is the largest technical risk. ER-local Ephemeral Accounts are not themselves committable L1 accounts; the application must prove an authenticated state-copy path into persistent accounts [M1–M4]. Merely serializing chunk data on the browser and sending a hash to Solana is not sufficient. The following is a proposed design, not an already working MagicBlock feature. Do not start real-value trading or promise durable locked worlds before proof.

### 14.1 Snapshot representation

WorldRecord stores canonical name, generator version, seed, locked owner, permission epoch and manifest address. Manifest records finalized checkpoint epoch, codec version, page set/bank, total encoded length, digest(s), required auxiliary state and settlement receipt reference. Persistent pages contain actual bytes, not links. Initial payload target 8,000 bytes/page, with headroom below SDK and validator account/commit limits. Test real serialized size, transaction account limits, CPI constraints and CU. Do not assume one transaction can read 104 chunks or commit all pages.

Use deterministic versioned codec selected by measured serialized size: seed-only for unchanged terrain, sparse delta with sorted positions, RLE for repeated tiles, palette packing for low diversity, raw fallback. For raw terrain, serialize row-major `u16` layer arrays without edge padding: 24,000 bytes. Validate exact dimensions, layer count, unique sorted delta entries, allowed tile IDs, lengths, run counts, maximum expansion and no trailing data. Digest binds canonical decoded data, world identity, seed/version and checkpoint epoch. Store plant timestamps and object metadata whenever introduced; raw terrain size alone is not total persistent state. An unchanged world can omit terrain pages, but ownership metadata still requires storage.

### 14.2 Proposed checkpoint state machine

```mermaid
stateDiagram-v2
  [*] --> Active
  Active --> Preparing: funds reserved and epoch selected
  Preparing --> Staging: conflicting writes fenced
  Staging --> Submitted: canonical pages and receipts built
  Submitted --> Verifying: authenticated settlement observed
  Verifying --> Finalized: all required writes durable and verified
  Finalized --> Active: reopen or finish close
  Preparing --> Recovering: interruption
  Staging --> Recovering: interruption
  Submitted --> Recovering: partial or unknown outcome
  Verifying --> Recovering: mismatch
  Recovering --> Staging: safe retry
  Recovering --> Active: safe abort only before irreversible effects
```

1. Begin with monotonic checkpoint epoch and budget, validate lock/owner/fence. Freeze conflicting gameplay mutations for MVP. Each pending inventory change belongs to this epoch or a compatible durable receipt. No new economic effects once freeze begins.
2. Enumerate canonical dirty chunk revisions, snapshot manifest and all relevant pending economy obligations. Stage bounded batches by program-owned instructions. Each batch validates source account identity, generation, epoch, revision and canonical page offset. Compute page content from authoritative ER state; a client may relay addresses and trigger instructions but cannot assert source contents.
3. Prepare persistent destination pages and receipt accounts using actual supported delegation/CPI/intent APIs. Stage pages separately from the last finalized manifest; do not overwrite the only durable copy before publication. Double-bank or immutable staging pages are alternatives; compare storage cost, recovery and page cleanup.
4. Submit supported commitment/settlement. Treat scheduling acknowledgment, ER confirmation and L1 finality as distinct statuses. Record expected page versions, digest, settlement identifier and idempotent nonce. Verify callback authority and transaction state on the base layer; do not accept arbitrary client signatures as proof of finalized state.
5. Publish new manifest only when all required pages and economic deltas belong to the same epoch and satisfy the finalized receipt gate. Where several L1 transactions are required, stage inventory effects as non-spendable reservations until final publication. If the supported mechanism cannot securely coordinate all necessary writes, disable valuable affected gameplay and revise design. Do not assume cross-layer transactions are atomically rolled back together.
6. Mark receipt consumed, release applicable pending inventory, unfreeze gameplay, or proceed to close. Reclaim stale pages/accounts only when no finalized manifest or pending recovery references them. Refund canonical funder. Cleanup can be retried independently without changing committed game result.

### 14.3 Save triggers and cost policy

| Trigger | Policy |
| --- | --- |
| Apply World Lock | Initial durable snapshot/metadata and economic fence required. |
| Locked world dirty while active | Checkpoint after bounded amount of change or time, only within funded reserve. Initial candidate 5–15 minutes is a proposal, not fixed schedule. |
| Single player exits | Resolve affected inventory obligations; do not automatically save every chunk. For locked-world item changes may require coupled checkpoint before release. |
| Last player exits / lease expiry | Final checkpoint if locked and dirty; resolve inventory; cleanup after finality. |
| Permission/ownership transfer | Fence old authority and finalize relevant state before new owner may mutate. |
| Unlocked world closes | No durable terrain promise; settle eligible inventory and resolve any durable item obligations first. |
| Reopen locked world | Verify manifest and actual payload, reconstruct terrain from seed + snapshot; fund active storage lazily. |

Checkpoint interval trades cost against durability and play interruption. Count per-account commit quotas and funding. Optimize via dirty pages or versioned copies only after the freeze-based design works. UI explicitly shows `Pending in ER`, `Saving`, `Saved on Solana`, `Recovery required`, `Funding required`; never label an ER-only result as saved permanently.

### 14.4 Crash and recovery gates

| Fault | Required invariant / recovery |
| --- | --- |
| Browser closes after submit | Reconnect reads canonical outcome, not resubmit blindly. |
| ER loses uncommitted chunks | Restore last finalized locked snapshot. Freeze affected inventories; resolve known receipts before any trade. Unlocked common terrain can reset. |
| Partial page commitment | Prior finalized manifest remains valid; complete missing pages or safe abort according to receipt state. |
| Some economic deltas finalized | Cannot roll back terrain or release old inventory inconsistently; recover to compatible epoch, or keep assets fenced. |
| Replayed receipt/callback | Once-only nonce and authenticated origin; no additional effects. |
| Insufficient reserve mid-save | Prioritize pre-funded finalization path, reject new dependent writes; no developer fallback. |
| Offline owner/funder | Authorized funded caller can complete; otherwise pending state is visible. |
| Corrupt/unsupported codec | Reject publication or restoration; retain prior finalized state. |

Uncommitted ephemeral edits cannot be guaranteed recoverable if ER state disappears before persistence. Avoid irreversible valuable actions unless their loss/settlement policy is safe and disclosed. A storage price advantage is not evidence that durable snapshots can be safely implemented. If copy/commit path fails, fallback candidates: fewer/larger delegated persistent chunks or persistent mutable pages; measure and approve revised cost/performance tradeoff. Never silently introduce an off-chain database.

## 15. Inventory, items and economic consistency

Inventory is not an unlimited mintable SPL balance. Item quantities are program-owned numeric stacks; `$LOCK` is a separate SPL token. Use a single exclusive inventory lease per wallet across all active worlds. When inventory is delegated, base marketplace must not spend its stale copy. Freeze/settle before transferring between incompatible execution environments. The program validates item ID, allowed quantity, capacity, nonce and operation-specific conservation. Checked arithmetic; no negative balance or wraparound.

A block destruction creates common resources under explicit generation rules. A placement consumes an item. Crafted output follows a versioned recipe and consumes required inputs. Harvest checks stored crop identity, ownership/permission, growth clock and already-harvested flag; avoid relying on client timers. Plant metadata must be included in durable snapshot. Keep farming/rare recipes disabled until tested against rollback and unlimited common-resource conversion.

### 15.1 Pending asset semantics

Distinguish local optimistic inventory, accepted ER inventory and L1 settled spendable inventory. An accepted ER item can participate in local actions only under the same authoritative lease. Cross-world transfer, marketplace listing and cash-out require compatible finalized settlement. Any pending debit or credit affected by locked terrain must be fenced until corresponding checkpoint/receipt is finalized; spent rare items cannot reappear when terrain rolls back. Temporary worlds may reset basic natural material but must never recreate player-owned rare placed items or duplicate settled credits.

Keep bounded pending operation records; define maximum outstanding quantity/value and outstanding epochs before accepting further actions. Test conservation including failed/retried place, craft, harvest, trade, close, reset, transfer and rollback. Use a test oracle for conservation across world, inventory, listing escrow and receipts. For renewable natural blocks, compare against explicit authorized production rather than falsely requiring constant global item supply.

### 15.2 Token economy

Fixed-supply SPL mint; no gameplay minting. Mint allocation, total supply, decimals, initial distribution, vesting, token launch and mint/freeze authority policy TBD. Before production, verify immutable max supply strategy (e.g. revoke mint authority after authorized issuance if selected) and disclose any remaining admin permissions. Token transfers use canonical mint and token program; validate decimals/amounts in base units, source/destination owners and vault PDA authority. Do not trust ticker text. No external liquidity, price or earning guarantees.

Users acquire `$LOCK` from other users through trade or separately funded and approved distribution, not from each mining action. Common resources may have little or zero market value. No protocol promise to buy them with `$LOCK`. Token amount for World Lock is independent of SOL rent and settlement quote. Developer revenue sources: marketplace fee (2% proposed), optional lock activation charge and cosmetics. Fee recipient, rounding and max fee are explicit; no hidden automatic token sales to fund SOL. No wager-to-earn mechanics.

## 16. World Lock, ownership and marketplace

### 16.1 Lock claim workflow

1. Claimant chooses current unlocked world, obtains quote of token amount, SOL durable storage, stage accounts and settlement reserve. Wallet approves with bound amount and expected name/generation/epoch.
2. Program reserves canonical name in `LockPending`; prevent simultaneous successful claims. Validate canonical L1 registry and route, fence edits and permission changes.
3. Deposit token to canonical vault if escrow model selected, or apply approved burn/fee policy. Escrow remains a proposal from GDG; do not implement irreversible burn without explicit approval. Allocate/stage durable metadata, snapshot and receipt accounts using claimant funds.
4. Authenticated snapshot settlement and relevant inventory gates complete. Activate world owner and lock semantics only after required durable state is finalized. UI shows pending until then.
5. On safe cancellation, release only funds/state that have not become irreversible obligations. Refund policy must be explicit, including already-incurred fees. If recovery is required, do not hand ownership to another claimant until resolved.

Owner and builder permission checks are authoritative; default locked world is public to enter if allowed by product policy, edits restricted to owner/authorized builders. Permission changes are epoch-fenced; old cached rights or old session requests cannot mutate. Avoid writing shared WorldRecord on every gameplay action. For public access without edit permission, spectator/session costs still follow player-funded rule.

### 16.2 Ownership transfers and unlocks

World sale operates on a finalized world, no conflicting active lease or unsettled obligations. Use a versioned listing and expected owner/epoch. Transfer token payment, ownership and rights to WorldLock vault atomically in one L1 transaction where possible; otherwise stage and fence with explicit receipt. Original SOL storage depositor's refund rights do not automatically follow token ownership unless policy explicitly defines that. Document separately who owns snapshot rent balance, vault funds and remaining reserve. World close/unlock policy, inactivity and refund eligibility TBD; never allow silent world deletion. No NFT standard required for MVP.

### 16.3 Player-to-player trading

Base-layer marketplace only trades settled assets. Listing reserves exact quantity; buying verifies listing nonce/version, owner, expiry, item mint/type, quantity, max price, fee and buyer authority. Token debit, seller receipt, fee transfer and item ownership transfer must be one atomic base transaction for the simple flow. Cancellation releases reserved item once. Prevent double sale, self-inconsistent escrow, stale fee quote and account substitution. World sale uses separate listing type. No market-making or artificial volume by developer. Ephemeral SPL Token integration [M5] is optional later, not necessary to trade settled assets in MVP.

## 17. Security requirements

Pinocchio gives lower-level control; developer must explicitly validate every input. Optimization never removes invariants. Centralize reusable safe validators but keep business checks inside feature instructions. Audit all unsafe Rust and CPI boundaries. Treat client, RPC responses, session signer input and account data as untrusted until checks pass.

| Threat | Control |
| --- | --- |
| Wrong account/owner/PDA | Validate actual expected program ownership, seeds, bump, data length, type/version and canonical relation. |
| Unauthorized write | Verify signer, session scope/expiry/revocation, permissions, current lease and authority epoch. |
| Malformed bytes / memory alias | Checked parsing, checked offsets, no unchecked cast, duplicate role/alias validation, bounded lengths. |
| Fake balance or token | Canonical mint/program IDs, account owner and vault signer; no arbitrary CPI target. |
| Replay and stale request | Monotonic nonce, generation ID, session ID, receipt consumption and version fences. |
| Speedhack / reach | Program-owned timing budget, fixed-point rules, bounded substeps and distance checks. |
| Same-block race | Atomic removal + credit; expected tile/version and serialization on same writable account. |
| Chunk bootstrap race | Idempotent canonical creation, one initialized account and authorized payer. |
| Reserve drain | Consent, per-user/per-world caps, instruction scope, no global developer payer, bounded resize/cleanup. |
| Duplicate refund | Canonical beneficiary, native protocol validation, once-only close/claim. |
| Cross-ER double spend | Exclusive lease and canonical route fencing; reject stale base reads for economic mutations. |
| Settlement forgery | Authentic supported ER-to-L1 mechanism, canonical source and receipt checks. |
| Denial of service | Bound account counts, input sizes, retries, session time, quota and action rates; rate limiting cannot eliminate all bots. |
| Admin abuse / upgrade | Separate admin and treasury, minimal authorities, release policy and transparent changes; multisig/upgrade authority strategy before real-value launch. |

Fail safely on unsupported program versions and wrong cluster. User cannot force another wallet to fund action merely by passing its pubkey. The session signer must not have a general spend authority over user funds. Separate public browse/preview from funded transactions. No claims of complete bot prevention: economic policy accepts renewable basic materials, monitors abuse of scarce assets and network capacity. Avoid logging private keys and sensitive wallet approval material. Legal review and independent security review are release gates, not included in technical POC.

## 18. Build, deployment and operational model

### 18.1 Environments

| Environment | Purpose | Token value |
| --- | --- | --- |
| Local pure Rust | Unit/golden/property tests | None |
| Local SVM | Program validation, deterministic account transitions | Test only |
| Local MagicBlock validator + compatible base validator | Actual delegation, ephemeral account, checkpoint/refund integration | Test only |
| Devnet | Multi-browser, user-funded onboarding simulation, network and load characterization | Test only |
| Mainnet | After gates and explicit launch approval | Real assets, if legally reviewed |

Environment config holds cluster URL, game program ID, MagicBlock route/validator ID, expected external programs, token mint and schema version. Separate deployment keys; never commit wallet keypairs, secrets or production funding credentials. Verify endpoint and program ID at startup. Build static frontend with content-hashed assets and version handshake so cached old client cannot send incompatible instructions. Do not put secret RPC credentials in WASM/JS bundles. Public endpoints have limits; restricted credentials may require separately budgeted proxy/service, not a gameplay authority.

### 18.2 Suggested commands (not yet run)

These are planned commands; final scripts depend on actual workspace and pinned tools. Document commands in README when repository exists. Do not report them as passing merely because they appear here.

```bash
cargo fmt --all -- --check
cargo check -p game-core -p game-protocol
cargo test -p game-core -p game-protocol
cargo check -p game-client --target wasm32-unknown-unknown
cargo check -p game --target wasm32-unknown-unknown
cargo test -p game
cargo clippy -p game-core -p game-protocol -p game-client -- -D warnings
cargo build-sbf --manifest-path programs/game/Cargo.toml
```

Use distinct package names if app and program would collide (e.g. `sandbox-game` and `sandbox-program`); update command names together with manifests. Use per-target features for WebGL/native, not indiscriminate `--all-features`. `cargo run` for native and documented Trunk/equivalent build for WASM after setup. Run program tests with pinned LiteSVM/Mollusk and the actual local ER integration scripts. Deployment via approved Solana CLI flow; verify deployed binary and upgrade authority. No `anchor build`, `Anchor.toml`, or Anchor CLI. CI separates host, WASM and SBF build jobs to avoid incompatible toolchain assumptions.

### 18.3 Observability and operations

Track RPC failures, WebSocket lag, accepted/rejected TPS, CU per action, world/session count, checkpoint duration, pending receipt age, reserve exhaustion, account closure and refunds. Public read-only index may be derived from authoritative accounts and rebuilt, never mandatory for recovery. No database needed for game state. Keep operational budget for hosting and RPC separate from user storage costs. Zero developer subsidy does not mean zero developer operating expense. If keeper or dedicated validator is required, identify who funds it before launch; no assumed free public capacity.

## 19. Testing and validation — Arctis-aligned

Use native Rust tests and Bevy minimal app/schedule tests. Unit tests can be colocated under `#[cfg(test)]`; integration tests in relevant Cargo package `tests/`. Do not apply frontend/backend executable validators to Bevy or Pinocchio. Arctis game has documented architecture guidance, not a bundled executable game validator [A1][A7]. Rust privacy and compile checks do not prove ECS writer ownership, schedule correctness or asset loading. Record manual inspection and runtime evidence separately.

| Test category | Cases / evidence |
| --- | --- |
| Pure rules | Name normalization, seed parity, all 104 chunk coordinates, edge padding, protected spawn, inventory bounds, checked arithmetic, deterministic physics. |
| Protocol | Golden instruction/account bytes, exact lengths, versions, invalid encodings, unknown opcodes, PDA vectors. |
| Bevy feature integration | Minimal plugins + public commands; correct state writer and observation; no authoritative mutation from presentation. |
| Scheduling/lifecycle | Same-tick ordering, deferred commands, world enter/exit/re-entry, stale events, lost connection, no duplicated subscriptions. |
| Rendering/assets | Native and real-browser WebGL smoke, texture paths, chunk update, resize, hotbar input, asset packaging. |
| SBF instruction tests | Valid/invalid signers, account owner/alias, permission, cooldown, atomic break/place, overflow, replay. |
| Actual ER integration | Self-funded sponsor setup, create/resize/close if used, native refund, session authorization, route and callbacks, commit/undelegate. |
| Persistence | Codec roundtrip, prior version, malformed snapshot, staged pages, L1 finality and restore from Solana only. |
| Failure injection | Disconnect and ER restart at each checkpoint stage; duplicate receipt, stale epoch, partial commit, budget exhaustion. |
| Economic invariants | No extra rare asset or token, no duplicate sale/refund, common renewable source explicitly allowed, inventory/terrain coupled consistency. |
| Multiplayer load | 2 real clients then 10/25/50/100 simulated; distinct and shared chunks; 101st admission rejected; 1,400 tx/s workload. |
| Cost validation | Actual lamports pre/post for two independent user wallets, no developer payer, quantify storage vs fee vs reserve vs refund. |

### 19.1 Acceptance gates

| Gate | Exit evidence required |
| --- | --- |
| G0 — compatibility | Pinned dependency matrix; host client, actual WASM client, program SBF compile; supported MagicBlock version recorded. |
| G1 — funded session | Two independent wallets fund their own sessions and one chunk; canonical offline refund proof; no developer charge. |
| G2 — authority | Two clients join same world, move, edit separate tiles and race same tile; accepted state consistent; invalid actions rejected. |
| G3 — durable path | Apply lock, stage program-generated snapshots, commit to L1, close ER accounts and reconstruct all tiles from Solana; no off-chain payload. |
| G4 — settlement safety | Recovery/failure injection demonstrates no duplicate value, exclusive inventory lease and once-only receipts/refunds. |
| G5 — performance | 100 active players, sustained workload at target rates, bounded p95 latency on stated hardware/region, no lost accepted update, reject 101st. |
| G6 — production economics | Actual mainnet-like cost quote and policy, funded cleanup/keeper, reserve caps, clear onboarding and world pricing. |
| G7 — real-value launch | Independent security review, legal/regulatory review, supply/fees/admin choices approved, recovery runbook and release approval. |

Record each gate as `PASS`, `FAIL`, or `NOT RUN` with commands, commit, version, environment, measured results, logs and reason. All gates are **NOT RUN** as of this document. Do not count a local SVM test as MagicBlock compatibility evidence, a native build as browser compatibility, or a headless test as rendering proof.

### 19.2 Architecture review checklist

- Map changed paths to composition, named feature, shared, protocol/core, or program; inspect import/visibility and declared public contracts.
- Check ECS writer ownership, scheduling, asset dependencies, serialized identity and transition cleanup.
- Check cross-crate dependencies with `cargo metadata` / `cargo tree`; verify forbidden engine/network dependencies absent from SBF build. A graph does not validate all module edges.
- Run relevant native, WASM, SBF and runtime checks and report unavailable tests with reasons. Add custom architecture checking only after real project and positive/negative fixtures; no fake blanket validator.

## 20. Implementation phases

ROADMAP will contain detailed tasks; these phases are dependency order, not time estimates or promises.

| Phase | Deliverable | Gate |
| --- | --- | --- |
| 0 | Initialize Cargo workspace, inspect/install Arctis game + monorepo, pin toolchains, minimal Bevy/native/web and Pinocchio build. | G0 |
| 1 | Minimal MagicBlock Pinocchio probe: user-funded ER, session, ephemeral account create/update/close, refund; prove authenticated copy to durable page. | Early G1/G3 |
| 2 | Offline prototype with shared generator, tiles, player movement, camera, break/place and inventory; Arctis feature structure. | Native/WASM and core tests |
| 3 | Authoritative multiplayer: admission, subscriptions, local prediction, two real clients and block action invariants. | G1/G2 |
| 4 | Locked-world snapshot, owner permission and inventory epoch settlement, full recovery/failure injection. | G3/G4 |
| 5 | 100-player load and cost validation; optimize based on measurements. | G5/G6 |
| 6 | Farming/crafting, test token, World Lock economic policy and marketplace. | Regression G3–G6 |
| 7 | Security review, legal review, production readiness; launch only after approval. | G7 |

Do the small settlement proof before investing heavily in gameplay or real token launch. Preserve 100-player target but do not claim it delivered until measured. If pure Rust browser client fails, try thin adapter without changing game engine. If snapshot protocol fails, revise persistent account model and cost assumptions, not product's no-off-chain-state constraint.

## 21. Open technical decisions and known risks

| Decision / risk | Status | Required next action |
| --- | --- | --- |
| Bevy version and web renderer features | Proposed 0.20.x; exact pin unknown | Compile native + wasm, test actual browser support. |
| Rust/Pinocchio/MagicBlock dependency set | GATE | Pin compatible deployed validator and SDK; test SBF build. |
| Rust-only browser wallet and ER routing | GATE | Real signer/subscription/funding test; thin TS fallback allowed. |
| Sponsor allocation/refund semantics | GATE | Verify supported payer authorization, per-user contributions, offline recipient behavior and no shared-payer drain. |
| Active world discoverability and fencing | GATE | Prove canonical name/lifecycle lookup on pinned ER, define L1 fence if needed. |
| ER-local to durable data copy | Critical GATE | Authenticated on-chain transfer of actual payload and L1 finality, not client-written snapshots. |
| Inventory/terrain coupled publication | Critical GATE | Prove no duplication on partial commits and outage; restrict economy if unresolved. |
| Snapshot encoding / staging | PROPOSED | Measure bytes, max accounts per transaction, commit cap, CU and deposit cost. |
| Player load | GATE | Benchmark real instruction mix and network fan-out; no theoretical throughput claim. |
| Fee quotes / public ER availability | GATE | Verify current protocol price, provider limits and reserve requirements. |
| World Lock token policy / fees | TBD | Approve token supply, amount, escrow/burn, unlock and refund/transfer rights. |
| Farming rules and player overlap on place | TBD | Specify tile metadata, safe collision policy and economic rules before enablement. |
| Background cleanup | GATE | Prove pre-funded caller path; account expiry alone does not execute transaction. |
| Legal and upgrade authority | TBD / G7 | Review real-value issuance, marketplace, target jurisdictions, admin policy. |

## 22. References and agent handoff

The following public references were read for this design or carried from GDG as implementation verification targets. Source branch `main` can change. Arctis game and monorepo references were reviewed on 15 December 2026; no local plugin install or runtime validation was performed. Re-read the pinned skill and applicable upstream docs before implementation.

### Arctis (primary architecture standard)

- [A1] [Game skill](https://github.com/ranaufalmuha/arctis-skills/blob/main/skills/architecture/game/SKILL.md)
- [A2] [Structure](https://github.com/ranaufalmuha/arctis-skills/blob/main/skills/architecture/game/references/structure.md)
- [A3] [Bevy adapter](https://github.com/ranaufalmuha/arctis-skills/blob/main/skills/architecture/game/references/engines/bevy.md)
- [A4] [Boundaries](https://github.com/ranaufalmuha/arctis-skills/blob/main/skills/architecture/game/references/boundaries.md)
- [A5] [Lifecycle](https://github.com/ranaufalmuha/arctis-skills/blob/main/skills/architecture/game/references/lifecycle.md) and [Assets](https://github.com/ranaufalmuha/arctis-skills/blob/main/skills/architecture/game/references/assets.md)
- [A6] [Multiplayer](https://github.com/ranaufalmuha/arctis-skills/blob/main/skills/architecture/game/references/multiplayer.md)
- [A7] [Testing](https://github.com/ranaufalmuha/arctis-skills/blob/main/skills/architecture/game/references/testing.md) and [Enforcement](https://github.com/ranaufalmuha/arctis-skills/blob/main/skills/architecture/game/references/enforcement.md)
- [A8] [Monorepo skill](https://github.com/ranaufalmuha/arctis-skills/blob/main/skills/architecture/monorepo/SKILL.md)
- [A9] [Repository README and installation](https://github.com/ranaufalmuha/arctis-skills), [AGENTS template](https://github.com/ranaufalmuha/arctis-skills/blob/main/templates/AGENTS.md)

### Program and network

- [P1] [Pinocchio source and examples](https://github.com/anza-xyz/pinocchio)
- [M1] [MagicBlock Ephemeral Rollups SDK](https://github.com/magicblock-labs/ephemeral-rollups-sdk)
- [M2] [Pinocchio integration crate docs](https://docs.rs/ephemeral-rollups-pinocchio/latest/ephemeral_rollups_pinocchio/)
- [M3] [ER fees, commits and refunds](https://docs.magicblock.gg/pages/ephemeral-rollups-ers/introduction/fees-and-commit-economics.md)
- [M4] [MagicBlock documentation index](https://docs.magicblock.gg/llms.txt), [validator source](https://github.com/magicblock-labs/magicblock-validator), [developer skill](https://github.com/magicblock-labs/magicblock-dev-skill). The direct Ephemeral Accounts documentation URL from GDG was not retrievable during this TDD review; use current index and SDK for exact CPI/refund requirements.
- [M5] [Ephemeral SPL Token source](https://github.com/magicblock-labs/ephemeral-spl-token)
- [M6] [REDLINE](https://github.com/magicblock-labs/redline)
- [S1] [Solana account structure](https://solana.com/developers/docs/core/accounts/account-structure), [minimum balance RPC](https://solana.com/docs/rpc/http/getminimumbalanceforrentexemption), [reduced rent](https://solana.com/upgrades/reduced-rent)
- [B1] [Bevy official docs and examples](https://bevy.org/), [Cargo package layout](https://doc.rust-lang.org/cargo/guide/project-layout.html)
- [B2] Candidate client crates: [wasm_client_solana](https://docs.rs/wasm_client_solana/), [wallet_standard_browser](https://docs.rs/wallet_standard_browser/). These links are candidates from earlier design discussion, not verified compatibility evidence.

### Agent handoff

1. Install/use `game` and `monorepo` skills from [A9] at a pinned revision; choose project scope. Read root `AGENTS.md` if present, GDG and TDD. For a narrow Bevy-only task use `game` directly; for shared-crate/program/client work coordinate across packages via `monorepo`.
2. Inspect existing manifests, actual engine and toolchain versions, source/asset roots, module and state ownership before coding. Do not force migration if equivalent native layout already exists.
3. Read Arctis Bevy adapter and relevant lifecycle, multiplayer, assets and testing references. For Pinocchio/MagicBlock tasks read pinned SDK guidance and adapt it without changing selected stack.
4. Implement one vertical slice at a time; no empty scaffold, no premature token launch or new infrastructure. Update architecture record when public contracts/state ownership change.
5. Record validation actually run and any blockers. Document decisions as proposals until approved/tested. Keep GDG aligned with TDD; remove superseded technical recommendations in the next requested GDG revision.

**Current deliverable:** technical design only. No repository initialization, package install, build, smart contract deployment, validator run, security audit or performance benchmark has been performed. The TDD is a companion to GDG, not proof of working integration.
