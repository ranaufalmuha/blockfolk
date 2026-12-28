# Blockfolk — Development Roadmap

**Version:** 0.1.0  
**Date:** 15 December 2026  
**Status:** Pre-production / implementation not verified  
**Product:** Blockfolk — Fully On-chain Multiplayer Sandbox  
**Primary references:** [GDG.md](./GDG.md) v0.2.0; [TDD.md](./TDD.md) v0.1.0  
**Stack:** Rust, Bevy, Pinocchio, Solana, MagicBlock, WebAssembly, Cargo Workspace, Arctis Architecture

> Build. Farm. Trade. Own your world.

Dokumen ini adalah execution plan, bukan spesifikasi gameplay atau pengganti TDD. Tujuannya adalah mengubah requirement Blockfolk menjadi pekerjaan kecil, berurutan, dapat diverifikasi, dan cocok untuk dikerjakan oleh solo developer bersama coding agent. Setiap task memiliki ID, prerequisite, scope dan acceptance criteria. Seluruh checkbox dimulai dalam keadaan belum selesai; tidak ada klaim bahwa repository, program, atau pengujian sudah tersedia.

## 1. Document authority and working rules

| Document | Responsibility |
| --- | --- |
| `GDG.md` | Perilaku produk, gameplay, ekonomi, player-facing policy. |
| `TDD.md` | Architecture, implementation constraints, account protocol, security, technical validation. |
| `ROADMAP.md` | Urutan pekerjaan, task IDs, dependencies, milestone dan evidence. |
| `AGENTS.md` | Aturan kerja coding agent; gunakan jika sudah tersedia. Roadmap tidak menggantikannya. |
| `README.md` | Cara menjalankan project sesuai kondisi aktual. |

GDG terbaru sudah menetapkan nama **Blockfolk**. Header TDD v0.1.0 masih menggunakan working title TBD dan referensi GDG v0.1.0; hal itu merupakan metadata lama, bukan perubahan scope. Sinkronisasi dilakukan sebagai task dokumentasi pertama, bukan alasan mengganti arsitektur. Nama ticker `$LOCK` tetap placeholder. Jika roadmap bertentangan dengan GDG/TDD, hentikan task yang terdampak dan catat discrepancy; jangan mengubah product rule diam-diam.

### 1.1 Constraints that must survive every phase

| ID (TDD) | Constraint |
| --- | --- |
| R01–R02 | World 100 × 60 posisi tile; 100 active players; chunk 8 × 8; maksimum 104 chunk; foreground/background; baseline `u16`. |
| R03 | Canonical world name, generation ID dan generator version; unlocked world disposable dan bisa berganti seed ketika reset. |
| R04–R05 | MagicBlock untuk active authority, Solana untuk durable terrain, inventory dan economic state; tidak ada authoritative off-chain DB/object storage; hash saja tidak cukup. |
| R06 | Zero developer subsidy untuk player transactions, storage, delegation dan settlement. User-funded sponsor/reserve; biaya bisnis tetap terpisah. |
| R07 | Dirt, rock, lava boleh renewable/unlimited; tidak ada mint `$LOCK` setiap bermain. |
| R08 | World Lock ownership, fixed-supply SPL Token sebagai unit pertukaran game; SOL untuk biaya protokol. |
| R09 | Web browser primary; native desktop target development/secondary. |
| R10 | Tidak ada aset bernilai nyata sebelum settlement, security, cost dan load gates lulus. |

Rust-first. TypeScript hanya fallback adapter browser jika diperlukan dan dibuktikan. Tidak menggunakan Anchor, Phaser, React, conventional game server atau database off-chain sebagai game authority. Jangan mengganti Pinocchio/Bevy karena lebih mudah mengikuti tutorial framework lain. Jangan mengimpor aset/kode Growtopia tanpa hak.

### 1.2 Arctis implementation rules

- Baca skill `architecture/game` beserta Bevy adapter dan references, serta `architecture/monorepo` dari revision yang dipin. Ikuti TDD §2, §5–7, §19. Skill web hanya berlaku jika memang ada web shell yang relevan; tidak memaksakan struktur HTTP backend ke Pinocchio.
- `apps/game/src/composition/`: app setup, plugin wiring dan cross-feature orchestration. `features/<name>/`: state owner, public contracts, gameplay, presentation, infrastructure sesuai kebutuhan. `shared/`: primitives independen; jangan menjadikannya tempat membuang domain logic.
- Gunakan Rust visibility, explicit acyclic public contract edges, designated ECS state writers, lifecycle cleanup dan feature-owned assets. Jangan membaca private internals feature lain atau menyembunyikan coupling melalui ECS query/event bus.
- `crates/game-core` untuk deterministic rules, `game-protocol` untuk wire contracts; keduanya bebas Bevy/network dependencies agar bisa dipakai SBF. `game-client` untuk transport/adapters; feature mengurus mapping dan lifecycle sendiri.
- Buat file/folder saat dibutuhkan, tidak melakukan empty scaffolding atau menambahkan abstraksi spekulatif. Unit tests Rust boleh colocated; integration tests di package `tests/`. Jangan mengklaim Arctis compliance hanya karena `cargo check` berhasil.

## 2. Milestones and critical path

| Phase | Deliverable | Exit evidence | Initial status |
| --- | --- | --- | --- |
| P0 — Foundation | Native, WASM, SBF toolchain dan baseline repository | G0 | NOT RUN |
| P1 — Feasibility | Minimal Pinocchio/MagicBlock probe: funding, refund, copy-to-durable, recovery | Early G1/G3/G4 | NOT RUN |
| P2 — Offline prototype | Playable Bevy sandbox, local test inventory | Native + WASM + core parity | NOT RUN |
| P3 — Online sandbox | Dua real clients, canonical world, gasless actions dengan user-funded setup | G1/G2 | NOT RUN |
| P4 — Persistence | Lock entitlement test, checkpoint/restore, inventory settlement, recovery | G3/G4 | NOT RUN |
| P5 — Scale and cost | 100 active players, real cost accounting, bounded cleanup | G5/G6 | NOT RUN |
| P6 — Test economy | Seeds, crafting, test token, World Lock, trading, closed alpha | Regression G1–G6 | NOT RUN |
| P7 — Release readiness | Independent review, approved economic policy, operational runbook | G7 | NOT RUN |

```mermaid
flowchart TD
  P0["P0: toolchain / G0"] --> P1["P1: funding + durable proof"]
  P1 --> Q{"Feasibility proven?"}
  Q -->|No| R["Record blocker; revise TDD; rerun probe"]
  R --> P1
  Q -->|Yes| P2["P2: offline gameplay"]
  P2 --> P3["P3: authoritative multiplayer / G1 G2"]
  P3 --> P4["P4: durable worlds / G3 G4"]
  P4 --> P5["P5: 100 players + cost / G5 G6"]
  P5 --> P6["P6: test-token economy + alpha"]
  P6 --> P7["P7: independent review / G7"]
  P7 --> L["Approved production rollout"]
```

**Critical path:** G0 → user-funded ER and authenticated durable-copy spike → multiplayer → coupled settlement → performance/cost → test economy → real-value release. Jangan menghabiskan waktu membuat marketplace, custom art atau token launch sebelum membuktikan bahwa arsitektur persistence dan biaya bisa bekerja. Offline work boleh menjadi eksperimen terbatas saat P1 terblokir, tetapi tidak mengubah gate atau memberi kesan feasibility telah lulus.

Tidak ada deadline kalender yang sudah disetujui. P0–P1 adalah discovery/feasibility, bukan feature delivery dengan estimasi pasti. Setelah P1, buat estimasi berdasarkan hasil aktual, revisi asumsi biaya dan catat critical path baru jika perlu. Jangan menjanjikan alpha 3–6 minggu sebelum risiko MagicBlock terukur.

## 3. Task execution protocol

Status task: `TODO`, `IN PROGRESS`, `BLOCKED`, `DONE`. Checkbox berarti `DONE` hanya jika acceptance criteria terpenuhi. Gate berbeda dari task: `NOT RUN`, `PASS`, `FAIL`, sesuai TDD §19.1. ID stabil dan tidak digunakan ulang; tambah suffix atau ID baru saat split scope.

Satu task ID per coding-agent run. Semua task di bawah menggunakan dependency antartask; jangan mulai task lanjutan bila prerequisite belum selesai. Jika task terlalu besar, pecah menjadi subtask yang dapat dites tanpa mengubah requirement. Simpan evidence dalam PR/commit atau log repository, bukan membuat checklist palsu. Tidak perlu scaffold folder dokumentasi tambahan hingga ada evidence nyata.

**Definition of Done (DoD) universal:**

1. Scope task selesai; tidak ada feature lain yang ditambahkan tanpa kebutuhan.
2. Implementasi mengikuti GDG/TDD dan Arctis, termasuk owner, contracts, dependency direction, privacy dan lifecycle. Review runtime writers dan asset ownership jika relevan.
3. Tests positif, negatif dan failure cases yang relevan dijalankan pada target yang tepat. `cargo fmt --check`, clippy dan test untuk crate terdampak; build native/WASM/SBF sesuai matrix. Jangan mengklaim command yang tidak dijalankan.
4. Dokumentasi dan interface yang terdampak diperbarui; tidak ada secrets, keypair, real funds atau production config tersimpan di repo.
5. Report: files changed, commands/results, test environment, known limitations, unresolved blockers dan next task ID. Mark `DONE` hanya setelah evidence diterima. Jika gagal, tetap `BLOCKED` atau `IN PROGRESS`.

## 4. P0 — Foundation and compatibility

**Goal:** membuktikan toolchain end-to-end dengan project minimal, bukan membuat semua module kosong. Reference TDD §2–9, §18–19.

### P0-01 — Synchronize baseline documents
- [x] **Status:** DONE. **Depends:** none.
- Scope: inspect actual repository dan GDG/TDD; selaraskan header TDD ke Blockfolk/GDG v0.2.0; tetapkan precedence; baca `AGENTS.md` jika tersedia. Jangan merevisi gameplay, token policy atau memilih versi dependency tanpa test.
- Acceptance: nama game konsisten, ticker placeholder, semua R01–R10 terlacak; unresolved decisions dicatat. Tidak ada source code feature dalam task ini.

### P0-02 — Install and pin Arctis references
- [x] **Status:** DONE. **Depends:** P0-01.
- Scope: resolve skill game + Bevy references dan monorepo dari repository Arctis; record commit/revision, cara instalasi yang benar dan applied rules. Periksa file lokal apabila agent sudah punya skill.
- Acceptance: revision dapat diulang oleh developer lain; ownership/allowed dependencies jelas; tidak mengklaim validator executable yang tidak tersedia. Buat aturan agent minimum bila `AGENTS.md` belum ada atau catat kebutuhan file terpisah.

### P0-03 — Bootstrap Cargo workspace
- [x] **Status:** DONE. **Depends:** P0-02.
- Scope: minimal root manifest, actual `apps/game`, `crates/game-protocol`, `crates/game-core`, `programs/game` sesuai kebutuhan build. `game-client` ditambah saat transport pertama dibuat. Ignore local secrets, generated artifacts dan target. Dokumentasikan host vs SBF toolchain.
- Acceptance: workspace metadata valid, lockfile dibuat Cargo, `cargo metadata` dan minimal checks sukses; tidak ada dependencies Bevy/network ke program/core/protocol; tidak ada empty feature tree.

### P0-04 — Bevy native smoke
- [x] **Status:** DONE. **Depends:** P0-03.
- Scope: Bevy minimal app dengan composition entry point; window/camera, satu sprite, resize dan exit. Kandidat versi dari TDD, pin yang kompatibel berdasarkan build.
- Acceptance: native runtime menampilkan scene, clean shutdown, log engine/toolchain; asset original atau berlisensi; minimal test app dapat dibuat tanpa full runtime.

### P0-05 — Bevy browser smoke
- [x] **Status:** DONE. Evidence: Trunk 0.22.2 build + Playwright Chromium headless shell WebGL2 smoke on 2026-12-15 (refresh, resize, Enter/D input, menu→world screenshot). **Depends:** P0-04.
- Scope: WASM build, minimal web shell, WebGL2 baseline, asset loading, input/resize dan browser diagnostics. Pilih Trunk atau equivalent dengan bukti, bukan karena popularitas.
- Acceptance: actual browser menjalankan scene; refresh, resize, keyboard input berhasil; tidak cukup hanya WASM compilation. Catat browser/OS dan ukuran build awal.

### P0-06 — Pinocchio SBF and protocol smoke
- [ ] **Status:** IN PROGRESS. **Depends:** P0-03. Evidence 2026-12-28: minimal Pinocchio program in `programs/game` (10-byte versioned envelope, 49-byte explicit-offset account, initialize/update with signer/writable/owner/length/discriminator/authority/checked-add validation; 6 native tests pass). SBF build passes with `cargo build-sbf --tools-version v1.59 --manifest-path programs/game/Cargo.toml` (platform-tools v1.48 / rustc 1.84 cannot compile edition 2024 workspace or pinocchio 0.12). Program deployed to local validator on non-default ports (`J7FCv9HEXaQWj2CdA2AfVZ5TbbcPAqgeeL1ztNcZc47Z`); validator panics on default ports here because port 8000 is already in use. Remaining: on-chain valid/invalid instruction invocation smoke and toolchain decision; see `docs/FEASIBILITY.md`.
- Scope: minimal versioned instruction dan account dengan explicit validation, build SBF; pin compatible Pinocchio/MagicBlock SDK/validator set. Native test harness plus actual local validator smoke.
- Acceptance: SBF artifact deploy dan instruction valid sukses; wrong signer/owner/data length gagal; host/SBF dependency matrix tercatat. Tidak ada Anchor dependency.

### P0-07 — Browser and native RPC/wallet spike
- [ ] **Status:** TODO. **Depends:** P0-05, P0-06.
- Scope: `game-client` minimal adapter; read RPC, account subscription, wallet discovery, sign/send minimal test transaction. Native menggunakan local test signer; browser gunakan supported wallet. Evaluasi ER routing compatibility; thin TS fallback hanya jika pure Rust gagal.
- Acceptance: actual browser signed transaction dan subscription update; native smoke; unsubscribe/reconnect; secrets tidak masuk UI/ECS logs. Jika adapter gagal, dokumentasikan blocker dan alternative, jangan mengubah engine.

### P0-08 — Record G0
- [ ] **Status:** TODO. **Depends:** P0-07.
- Scope: pin matrix host Rust/SBF, Bevy, Pinocchio, SDK, validator, browser packages, program IDs untuk environment. Add minimal CI checks sesuai target.
- Acceptance: G0 `PASS` dengan actual native/WASM/SBF evidence dan reproducible commands. Jika gagal, P1 blocked.

## 5. P1 — MagicBlock feasibility and funding

**Goal:** membuktikan cost model serta persistence dengan test account kecil sebelum gameplay lengkap. Reference TDD §11–14, §19–21. Hanya local/devnet/test environment dan test funds; tidak menggunakan aset bernilai nyata. User-funded test berarti masing-masing wallet membayar aktivitasnya sendiri; setup test faucet tidak dijadikan production subsidy.

### P1-01 — Pin and run local ER environment
- [ ] **Status:** TODO. **Depends:** P0-08.
- Scope: deploy minimal Pinocchio probe ke supported local Solana/MagicBlock environment; verify actual ER routing/delegation dan program IDs; capture logs.
- Acceptance: instruction pada ER dapat dibedakan dari L1; actual validator, bukan mock LiteSVM, digunakan untuk integration proof; wrong route ditolak.

### P1-02 — Self-funded sponsor and session setup
- [ ] **Status:** TODO. **Depends:** P1-01.
- Scope: dua independent wallets A/B dengan bounded consent, sponsor setup, fee payer, authorized session key, expiry dan revoke. Catat lamports sebelum/sesudah. Pisahkan wallet utama dari gameplay signer.
- Acceptance: A/B membayar sendiri; tidak ada developer payer; invalid, revoked, expired, wrong wallet/session ditolak; session tidak dapat transfer token/ownership atau menarik dana.

### P1-03 — Create/update/close Ephemeral Account
- [ ] **Status:** TODO. **Depends:** P1-02.
- Scope: create minimal chunk-like ER account dengan canonical ID, data size, payer; mutate via Pinocchio; verify subscription; close saat tidak ada pemakai/pending obligation.
- Acceptance: deposit dan ordinary transaction fee dibuktikan dari actual balance; no duplicate create/refund; wrong authority/close saat aktif ditolak; record supported CPI semantics.

### P1-04 — Two funders and offline refund
- [ ] **Status:** TODO. **Depends:** P1-03.
- Scope: A mendanai satu chunk, B mendanai chunk lain; keduanya berinteraksi. A offline, B/authorized caller menutup account setelah aman. Jika sponsor model perlu contribution ledger, buktikan bounded design, bukan developer custody.
- Acceptance: refund ke canonical beneficiary sesuai supported protocol; tidak ada double refund atau arbitrary recipient; unauthorized close gagal; funding exhaustion tidak menggunakan developer wallet. Jika offline refund tidak dapat dibuktikan, stop dan revisi policy.

### P1-05 — Authenticated ER-to-L1 durable copy
- [ ] **Status:** TODO. **Depends:** P1-03.
- Scope: minimal actual tile bytes dari ER-local account disalin oleh program ke persistent delegated page; commit/finalize; close temporary account; baca bytes dari L1 saja. Buktikan origin/authentication dan permission.
- Acceptance: payload identik setelah restore; client-supplied fabricated data, wrong epoch/account ditolak. Hash tanpa payload tidak cukup. Jangan mengasumsikan direct commit dari Ephemeral Accounts; gunakan supported mechanism atau block architecture.

### P1-06 — Minimal coupled settlement and recovery probe
- [ ] **Status:** TODO. **Depends:** P1-05.
- Scope: satu terrain mutation dan satu inventory delta; epoch, fence, stage, receipt dan publication. Simulasikan partial commit, duplicate callback, disconnect dan kehilangan ER sebelum/ sesudah final publication.
- Acceptance: tidak ada duplicated valuable item; pending non-spendable sampai compatible durable state final; old manifest tetap valid bila staging gagal; recovery bisa diulang tanpa side effect baru. Jika tidak ada secure coordination, disable valuable actions dan revisi TDD.

### P1-07 — Measure feasibility costs
- [ ] **Status:** TODO. **Depends:** P1-04, P1-06.
- Scope: actual rent RPC, ER deposit, setup, delegation, commit, close/refund dan caller reserve; catat account sizes, commit caps, fee policy dan environment. Bedakan refundable capital dari consumed fee.
- Acceptance: two-wallet balance reconciliation; no unexplained SOL movement; min budget dan actual fees tercatat. Rp1.296 active terrain dan 0.01 SOL onboarding hanya hypotheses/reference calculations, bukan quote.

### P1-08 — Architecture go/no-go
- [ ] **Status:** TODO. **Depends:** P1-07.
- Scope: review early G1/G3/G4, supported lifecycle, known trust/finality assumptions dan failure outcomes. Record probe evidence serta keputusan.
- Acceptance: funding/refund, actual authenticated durable payload dan recoverable coupled settlement terbukti dalam probe. Jika gagal, jangan lanjut economy; pertimbangkan lebih sedikit persistent delegated pages/chunks dan ukur biaya, dengan approval jika mengubah requirement. Tidak boleh fallback off-chain authoritative storage. Full G1/G3/G4 belum `PASS` hanya karena probe berhasil.

## 6. P2 — Offline playable sandbox

**Goal:** playable sandbox di native dan browser dengan shared deterministic core. Offline state adalah fixture/test saja; tidak boleh dipromosikan menjadi canonical inventory atau transferable asset. Reference GDG §3–5, §8, TDD §6–8.

### P2-01 — Shared protocol and deterministic types
- [x] **Status:** DONE. **Depends:** P1-08.
- Scope: fixed-width types, constants, error codes, item/tile IDs, versioned little-endian wire format; golden bytes dan invalid decode tests. Pisahkan storage layout dari runtime Bevy types.
- Acceptance: core/protocol compile host dan SBF-compatible; no unsafe padding/alignment assumptions, unknown version/opcode ditolak; bounds/overflow tests.

### P2-02 — World name, seed and generator
- [x] **Status:** DONE. **Depends:** P2-01.
- Scope: normalize/validate names, domain-separated seed with generation ID + generator version, deterministic integer generator; dirt/rock/lava dan protected spawn/bedrock sesuai product rules. No valuable natural resource.
- Acceptance: same canonical input → exact same tiles across host/browser/SBF test vectors; different generations may vary; protected spawn valid, invalid names rejected; generation version retained for locked worlds.

### P2-03 — Chunk grid and edge handling
- [x] **Status:** DONE. **Depends:** P2-02.
- Scope: tile-to-chunk mapping, 13 × 8 chunk grid, foreground/background, edge padding, chunk delta/read model. Initialize virtual chunks from generator without on-chain writes for preview.
- Acceptance: exactly 104 valid chunk coordinates; all 6,000 positions map correctly; padding outside 100 × 60 cannot be modified; local/global roundtrip tests.

### P2-04 — World feature and tile rendering
- [x] **Status:** DONE. **Depends:** P2-03.
- Scope: Arctis world plugin/contracts, tilemap rendering, camera-independent terrain projection, texture atlas/assets owner and dirty chunk redraw. Use actual Bevy pinned API.
- Acceptance: two layers render native/browser; change one chunk updates required geometry; no presentation write to authoritative state; correct asset path and exit cleanup.

### P2-05 — Deterministic movement and collision
- [x] **Status:** DONE. **Depends:** P2-03.
- Scope: pure fixed-point AABB tile physics, gravity, jump, boundary, collision and bounded timestep/input; shared test vectors. Resolve overlap policy with TDD before implementation.
- Acceptance: stable floor/wall/ceiling collision, no tunneling within approved speed/step range, no out-of-world movement; deterministic results in host and SBF. No Bevy physics dependency inside core.

### P2-06 — Player feature and camera
- [x] **Status:** DONE. **Depends:** P2-04, P2-05.
- Scope: input intent, predicted avatar, camera follow, visual animation; feature owns player state and consumes world `TileQuery` contract. Distinguish frame rendering from fixed simulation.
- Acceptance: move/jump playable native/browser, stable schedule order, clean world transition, no world→player private import.

### P2-07 — Inventory and hotbar
- [x] **Status:** DONE. **Depends:** P2-01, P2-06.
- Scope: stack rules/capacity, selected slot, inventory UI, pending/settled presentation placeholders. Local fixture items explicitly non-economic.
- Acceptance: quantity bounds, full inventory, invalid slot and overflow tested; UI observes state and emits intent; selection and projection writers explicit.

### P2-08 — Local break and place
- [x] **Status:** DONE. **Depends:** P2-07.
- Scope: reach, target tile/layer, cooldown, protected tile, collision policy, inventory consumption/credit, atomic pure rule transition. Composition passes player/item intent through contracts.
- Acceptance: invalid reach/cooldown/place rejected; successful break credits once, place consumes once; failed action leaves both states unchanged; different tile layers tested.

### P2-09 — World navigator and offline lifecycle
- [x] **Status:** DONE. **Depends:** P2-08.
- Scope: simple menu, enter named world, exit, reset preview, clear local state and assets; separate offline mode visually from actual online.
- Acceptance: repeat enter/leave/re-enter without duplicated entities/subscriptions; same name+generation reproducible; offline test items never become online balances.

### P2-10 — Offline milestone review
- [x] **Status:** DONE. Evidence: 28 core tests, 3 protocol tests, native/browser preview smoke; procedural placeholder tile sprites; smart-contract steps intentionally not started. **Depends:** P2-09.
- Scope: smoke native/browser, core/protocol parity tests, Arctis review; record minimal playable demonstration.
- Acceptance: player can move, jump, break and place in deterministic 100 × 60 world; inventory/hotbar reflect changes; no conventional backend. This is not G2, not production.

## 7. P3 — Authoritative online sandbox

**Goal:** dua real clients berinteraksi melalui actual MagicBlock ER; local prediction bukan authority. Reference TDD §9–13. Gunakan test funds saja.

### P3-01 — Program state and instruction registry
- [ ] **Status:** TODO. **Depends:** P2-10.
- Scope: implement actual versioned account layouts/PDA derivations and minimal opcodes for world, session, chunk and inventory; validate owner, signer, writable, discriminator, size, canonical addresses, duplicate accounts and checked arithmetic.
- Acceptance: golden account/instruction bytes match client; unauthorized account substitution fails; SBF build and negative tests; only necessary accounts introduced.

### P3-02 — Wallet onboarding and funded profile
- [ ] **Status:** TODO. **Depends:** P3-01.
- Scope: wallet feature plugin, player profile/inventory creation, cost quote, explicit wallet approval, ER funding and gameplay session authorization from P1. Show fee, deposit, reserve and beneficiary separately.
- Acceptance: two independent wallets complete onboarding without developer payer; insufficient balance and rejected signature safely handled; session permissions/expiry enforced; no silent top-up.

### P3-03 — Canonical online world bootstrap
- [ ] **Status:** TODO. **Depends:** P3-02.
- Scope: resolve name, active generation/route and durable record when present; initialize unlocked metadata/route with initiator funding. Prove fencing against concurrent bootstrap and stale world identity.
- Acceptance: two concurrent attempts resolve one canonical active lifecycle, no duplicate generation or charge; no client-supplied seed authority; show quote before allocating; virtual terrain preview does not create accounts.

### P3-04 — Admission, session slots and timeout
- [ ] **Status:** TODO. **Depends:** P3-03.
- Scope: 100 authoritative admission slots; individual player sessions, join/leave/heartbeat, bounded lease timeout and reclaim, explicit transition rules.
- Acceptance: 100 active sessions max, 101st rejected, race for last slot admits one, stale sessions cannot mutate; no shared writable global occupancy on every movement; reclaim requires valid triggered transaction.

### P3-05 — Lazy ephemeral chunks and first-modifier funding
- [ ] **Status:** TODO. **Depends:** P3-04.
- Scope: create 8 × 8 account on first mutation, canonical payer/refund mapping, authoritative generator initialization and validation, handle concurrent init and edge padding.
- Acceptance: A/B edits to existing funded chunk incur no additional chunk allocation; simultaneous first edit charges one allocation; unauthorized or insufficient funds rejected; no full 104-PDA delegation on world entry.

### P3-06 — Authoritative movement
- [ ] **Status:** TODO. **Depends:** P3-04.
- Scope: accept bounded movement intents with sequence and authoritative time/tick validation; read collision chunks; write only player's own state; session checks and anti-teleport.
- Acceptance: client cannot set arbitrary position; replay/out-of-order and excess speed rejected; gravity/jump match core; per-player writable accounts independent where no shared locks conflict.

### P3-07 — Atomic block actions and inventory lease
- [ ] **Status:** TODO. **Depends:** P3-05, P3-06.
- Scope: `break_block`/`place_block`, inventory exclusive lease, reach, cooldown, permissions, bounds, protected tiles, quantity and collision validation. Common natural resources only; any test inventory with durable obligations remains fenced until proven settlement.
- Acceptance: same block race gives at most one destruction credit; separate chunks preserve both changes; two edits on same chunk serialize safely; failed placement/break changes neither tile nor inventory; no shared writable GameConfig/WorldRecord bottleneck.

### P3-08 — WebSocket subscriptions and state projection
- [ ] **Status:** TODO. **Depends:** P3-07.
- Scope: route-aware initial snapshot + subscriptions, version/sequence ordering, stale update rejection, reconnect and resync. Feature adapters own subscription lifetimes; avoid reading stale L1 as current delegated state.
- Acceptance: two browsers observe identical accepted tile/player state; dropped/duplicate/out-of-order events reconcile; disconnect and rejoin without phantom players or duplicate listeners.

### P3-09 — Prediction and interpolation
- [ ] **Status:** TODO. **Depends:** P3-08.
- Scope: client prediction for local movement, authoritative correction with replay of valid pending inputs, remote interpolation and pending block feedback. Baseline 60 FPS/60 Hz local and 10 network updates/s; max block actions 4/s/player subject to measurement.
- Acceptance: injected latency/loss does not permanently diverge; rejected action visually rolls back; rendering does not wait for wallet approval each frame; p95 metrics captured, no claim of 100-player performance yet.

### P3-10 — Safe leave, reset and refunds
- [ ] **Status:** TODO. **Depends:** P3-09.
- Scope: leave world, last-player/expiry cleanup, freeze affected operations, resolve test inventory obligations before closing, canonical refund beneficiary and next generation ID. Pre-funded authorized caller only; if unfunded remain pending.
- Acceptance: offline funder refund verified in integrated world; no premature close, no repeat refund, no old session valid on new lifecycle; dirt/rock/lava regeneration is intentional, rare item replay is not.

### P3-11 — G1/G2 integrated review
- [ ] **Status:** TODO. **Depends:** P3-10.
- Scope: run two-real-client scenario, admission boundary, block race, invalid actions, independent funding and refund; preserve logs and balances.
- Acceptance: G1/G2 PASS with actual ER integration evidence; ordinary actions' observed fee reported separately from allocation/settlement. No production marketplace enabled.

## 8. P4 — Fully on-chain persistent worlds

**Goal:** durable world data and inventory obligations survive actual ER closure, without external authoritative payload. Reference GDG §6–7, TDD §14–16. Use a test-only entitlement/token fixture for lock flow; production SPL economics deferred to P6. The test entitlement must not bypass authentication, funding or fencing.

### P4-01 — Snapshot codec and durable layout
- [ ] **Status:** TODO. **Depends:** P3-11.
- Scope: canonical terrain encoding with seed/version, both layers, required tile metadata; bounded codec with raw fallback. Page sizes respect actual commit/transaction limits; manifest includes epoch, page identity and payload integrity.
- Acceptance: exact roundtrip for all 6,000 positions and metadata, compressible and incompressible cases, malformed/oversize inputs rejected; quote actual allocation size, including staging overhead.

### P4-02 — Checkpoint protocol and staged pages
- [ ] **Status:** TODO. **Depends:** P4-01.
- Scope: freeze/fence epoch, allocate or reuse funded pages, copy actual ER bytes inside supported authenticated path, commit pages, validate completion/finality, publish manifest, retain prior finalized state until safe.
- Acceptance: client cannot fabricate snapshot; partial page commit never exposes incomplete world; retries idempotent; stale callbacks and wrong page/epoch rejected. Do not equate ER acknowledgement with L1 finality.

### P4-03 — Inventory settlement and economic fence
- [ ] **Status:** TODO. **Depends:** P4-02.
- Scope: exclusive lease across worlds; pending debits/credits and once-only receipts; coordinated publication with world snapshot; reservations non-spendable until compatible finalized epoch.
- Acceptance: cross-world double lease denied; failed/partial settlement cannot duplicate spendable inventory, item or token; bounded outstanding deltas; durable valuable items cannot be resurrected by terrain rollback. If cross-layer coordination cannot be secured, block valuable affected actions.

### P4-04 — Lock claim lifecycle and funding
- [ ] **Status:** TODO. **Depends:** P4-03.
- Scope: canonical name reservation, LockPending, claim authority, test entitlement, owner-funded storage/reserve, initial checkpoint and finalized activation. Race two claimants; define safe cancellation of uncommitted funds.
- Acceptance: only one owner; no locked UI before durable confirmation; losing claim/refund correct; no unauthorized transfer or unfunded reservation; real token policy not hardcoded from examples.

### P4-05 — World ownership and permissions
- [ ] **Status:** TODO. **Depends:** P4-04.
- Scope: ownership feature and owner/builder permissions, epoch-fenced permission changes, public entry/read vs restricted edits; default policy follows GDG. Avoid per-action writable shared ownership account.
- Acceptance: owner/builder edits allowed, visitor edits denied; stale cached rights and old session cannot mutate after revocation; permission update consistent during active world.

### P4-06 — Dirty checkpoint, final save and budget exhaustion
- [ ] **Status:** TODO. **Depends:** P4-05.
- Scope: save on initial lock, bounded dirty checkpoints, last-player exit/lease expiry and before ownership transition. Candidate 5–15 minute interval only after measuring commit caps and fee reserve. Single player exit settles own obligations, not necessarily whole terrain.
- Acceptance: clean world not needlessly checkpointed; no dependent writes when finalization reserve insufficient; `Pending in ER`, `Saving`, `Saved on Solana`, `Funding required`, `Recovery required` shown accurately; no developer fallback.

### P4-07 — Dormant restore and cleanup
- [ ] **Status:** TODO. **Depends:** P4-06.
- Scope: close temporary accounts only after finalized state and inventory obligations are safe; refund beneficiaries; reopen from actual L1 payload plus deterministic generator; fund active accounts lazily.
- Acceptance: after closing all 104 active chunks in full-world test, fresh browser restores exact finalized terrain; no external DB/object storage or client cache needed; stale manifest rejected; cleanup cannot remove referenced pages.

### P4-08 — Failure injection and recovery runbook
- [ ] **Status:** TODO. **Depends:** P4-07.
- Scope: disconnect, ER interruption, partial commit, callback replay, failed publication, insufficient reserve, offline owner, corrupted codec and stale epoch at each stage. Test safe abort versus required recovery.
- Acceptance: finalized manifest preserved; no duplication of valuable asset across terrain/inventory; no double refund; pending operations visible/fenced; authorized funded retry works where supported. Uncommitted ephemeral edits may be lost and are disclosed.

### P4-09 — G3/G4 full verification
- [ ] **Status:** TODO. **Depends:** P4-08.
- Scope: demonstrate lock → modify → checkpoint → leave → close ER → restore and settle inventory; repeat with injected faults. Capture actual finalized accounts and balance receipts.
- Acceptance: G3/G4 PASS only with actual L1 data, full restoration and coupled settlement invariants; no workaround using manual client-uploaded trusted snapshots. Block P5/P6 if critical failures remain.

## 9. P5 — Scale, latency and production cost

**Goal:** validate 100 concurrent players and player-funded operational model under realistic workload. Reference GDG §14, §20; TDD §10, §13, §19. Performance targets are proposed engineering acceptance values, not measured SDK guarantees.

### P5-01 — Workload harness and telemetry
- [ ] **Status:** TODO. **Depends:** P4-09.
- Scope: custom Rust load client and/or REDLINE, individual funded simulated players, realistic account routing, sequence/cooldown and subscription fan-out. Measure accepted TPS, p50/p95/p99, failures, retries, CPU/CU, memory, bandwidth, RPC limits, finality and queue backlog.
- Acceptance: reproducible command/config/seed, recorded region/hardware/validator/version; measure end-to-end from submit to authoritative observation, not just HTTP response; no real user funds in harness.

### P5-02 — Progressive concurrency tests
- [ ] **Status:** TODO. **Depends:** P5-01.
- Scope: 10 → 25 → 50 → 100 simulated players; distributed and clustered chunks, same-chunk different-block writes, same-tile race, shared read dependencies, user-specific fee payers, 101st admission.
- Acceptance: 100 active players, no lost accepted update, no duplicate credit, 101st rejected until valid slot freed; identify shared writable bottlenecks including fee payer. Record any load-generator bottleneck separately.

### P5-03 — Sustained and burst benchmarks
- [ ] **Status:** TODO. **Depends:** P5-02.
- Scope: target 1,000 movement + 400 block action tx/s = 1,400 tx/s unbatched; burst target 3,000 tx/s; separate checkpoints, reconnect storms and multiple-world stress. Suggested initial 15-minute steady-state and 30-second burst windows are proposed, tune with evidence.
- Acceptance: record achieved successful throughput, latency distributions and correctness; target p95 block action under 150 ms in stated realistic network. Report missed targets as FAIL or approved TDD revision, never silently lower capacity; accepted events must not be lost.

### P5-04 — Profile and optimize measured bottlenecks
- [ ] **Status:** TODO. **Depends:** P5-03.
- Scope: analyze CU, account contention, wire layout, batching, network fan-out and client frame rate; optimize only measured hotspots. Preserve 8 × 8 chunks and 100-player requirement unless approved design change. Avoid unsafe zero-copy solely for speed.
- Acceptance: before/after reproducible benchmark; all security/regression tests pass; no new shared writable hot account; note if optimization alters latency/cost semantics. If no optimization needed, record evidence and close task.

### P5-05 — Real cost model and funding UX
- [ ] **Status:** TODO. **Depends:** P5-04.
- Scope: calculate fresh cluster quotes with actual account sizes and `getMinimumBalanceForRentExemption`, documented/current ER fees, actual balances and simulated/approved test transactions. Cover onboarding, full 104 active chunks, lock, raw/compressed/staged pages, inventory, periodic save, final commit, restore, refund and cleanup. Validate current provider/validator limits.
- Acceptance: distinguish refundable storage, consumed fees and reserves; two wallets reconcile; no hidden developer payer. Show live quote before charge; price assumptions in IDR not hardcoded. Record max lock capital and worst-case ongoing reserve, including staging copies and retries.

### P5-06 — Funded operations and multi-world lifecycle
- [ ] **Status:** TODO. **Depends:** P5-05.
- Scope: authorized user/caller-triggered checkpoints and cleanup, bounded reimbursement, stale lease and offline refund; test multiple active worlds and dormant restore. Specify operational hosting/RPC/ER costs separately from user subsidy.
- Acceptance: no autonomous execution assumption; offline user state can be resolved by funded allowed caller, or remains safely pending; reserve drain attacks fail; no silent subsidy; capacity and provider restrictions documented.

### P5-07 — G5/G6 review
- [ ] **Status:** TODO. **Depends:** P5-06.
- Scope: review measured load, cost and operational evidence; assess whether world ownership costs are acceptable against GDG; request explicit approval if economics or technical design need change.
- Acceptance: G5/G6 PASS with actual measured environment, cost quote, bounded funding/cleanup and disclosed limitations. Production/mainnet-like fee/provider conditions must be verified before claiming production economics. If test cluster differs, keep affected gate NOT RUN/FAIL until sufficient evidence.

## 10. P6 — Test-token economy and closed alpha

**Goal:** prove economic loop with test assets, not attract users using a promise of earnings. Reference GDG §7–11, TDD §15–17. Do not deploy a real-value mint or public sale in this phase.

### P6-01 — Minimal versioned item catalog
- [ ] **Status:** TODO. **Depends:** P5-07.
- Scope: dirt, rock, lava and small approved set of seeds/building items. Define explicit source/sink, stack max, placement, tradeability and rarity policy. Keep catalog small and data versioned.
- Acceptance: infinite natural common materials are intended; no uncapped conversion to rare asset or `$LOCK`; item IDs stable; unknown item cannot be manufactured by client.

### P6-02 — Planting and growth
- [ ] **Status:** TODO. **Depends:** P6-01.
- Scope: approved seed rules, inventory consumption, authoritative growth timestamps/eligibility, crop ownership and metadata included in snapshot; feature remains within world until separate owner needed.
- Acceptance: plant requires item and permission; growth survives restore; no client clock bypass; crop state canonical and bounded.

### P6-03 — Harvest and crafting
- [ ] **Status:** TODO. **Depends:** P6-02.
- Scope: harvest once, versioned recipes, atomic inputs/outputs, pending vs settled inventory semantics; reject unapproved rare recipe chains.
- Acceptance: harvest race credits at most once; failed craft consumes nothing; conservation property tests including reset, rollback and recovery; no valuable reward from common-resource reset exploit.

### P6-04 — Approve test token and economic specification
- [ ] **Status:** TODO. **Depends:** P6-03.
- Scope: document owner decisions for supply, decimals, initial distribution, mint/freeze authorities, lock amount and escrow/burn/fee policy, marketplace fee/rounding, unlock and refund/transfer rights. Use test parameters explicitly distinct from final production policy.
- Acceptance: test mint configuration approved; no example 100M supply, 2% fee or escrow treated as final; no price/earning guarantees. If unresolved, keep affected feature disabled.

### P6-05 — SPL token and World Lock integration
- [ ] **Status:** TODO. **Depends:** P6-04.
- Scope: canonical test SPL mint, token program validation, vault authority, approved lock policy; replace P4 entitlement fixture with actual token flow. Token ownership requirement separate from SOL rent/settlement reserve.
- Acceptance: correct test token amount; fake mint, wrong decimals/program, double claim denied; no gameplay mint; lock activates only after durable publication; cancellation/refund conforms to policy; no real-value funds.

### P6-06 — Marketplace for settled items
- [ ] **Status:** TODO. **Depends:** P6-05.
- Scope: create listing/reserve exact quantity, cancel, purchase using canonical test `$LOCK`; atomic L1 token debit/seller payment/fee/item transfer for simple flow; expiry, listing nonce, max price, explicit fee recipient.
- Acceptance: unsettled/delegated stale inventory cannot list; double sale/cancel/replay blocked; malicious account substitutions rejected; buyer/seller/fee totals reconcile; failed trade changes no economic state.

### P6-07 — World transfer and vault/refund ownership
- [ ] **Status:** TODO. **Depends:** P6-06.
- Scope: finalized world listing, fence old owner, settle obligations, transfer ownership/payment/vault rights atomically where possible; preserve explicit SOL rent depositor and reserve rights. Unlock/close only if policy approved.
- Acceptance: old owner/session cannot mutate after transfer; new owner can restore; no double sale/refund; if multi-tx flow necessary, staged/fenced receipt and failure recovery proven. Do not assume original rent refund rights automatically follow token.

### P6-08 — Player-facing financial UX
- [ ] **Status:** TODO. **Depends:** P6-07.
- Scope: wallet/session, balance, pending inventory, fees/deposits, funding errors, lock ownership, item trading and safe exit UX through Bevy contracts. Explain common resources may have zero value and token cash-out depends on external demand/liquidity and legal availability.
- Acceptance: no misleading “free” where setup/storage/settlement charged; explicit confirmation for fund spending and ownership transfers; gameplay signer cannot withdraw or trade unrestricted; accessibility/readability and web smoke checks.

### P6-09 — Closed test alpha and economy validation
- [ ] **Status:** TODO. **Depends:** P6-08.
- Scope: invite limited test users; measure onboarding completion, return rate, successful join/leave, block latency, actual storage/fee experience, trade intent and voluntarily purchased utility in a test economy. Collect feedback without storing authoritative game state externally; analytics optional/non-authoritative.
- Acceptance: documented cohort, metrics/limitations and issues; prioritize bugs over content expansion. Test token activity is not proof of paid demand or revenue. Keep test assets clearly non-redeemable.

### P6-10 — Full regression before release candidate
- [ ] **Status:** TODO. **Depends:** P6-09.
- Scope: rerun G1–G6 on full gameplay/economy implementation, including crops, ownership sales, listing conservation, actual account sizes and performance under realistic load.
- Acceptance: all prior gates remain PASS or release blocked; new costs and failure modes recorded; no legacy test bypass in release candidate.

## 11. P7 — Security and production readiness

**Goal:** production is a separate release decision; alpha completion does not authorize public token issuance or real funds. Reference TDD §17–21, GDG §17, §20–21.

### P7-01 — Threat model and security test expansion
- [ ] **Status:** TODO. **Depends:** P6-10.
- Scope: adversarial account owner/signer/PDA/alias/length checks, CPI targets, replay, session theft, stale delegation, reserve drain, overflow, same-block races, permission changes, malicious snapshot and settlement receipts, rollback and inventory conservation. Add fuzz/property tests for codecs and rules.
- Acceptance: documented threat model, exploit regression cases and coverage evidence; no unresolved critical/high issue; fail closed on unknown state and unsupported versions.

### P7-02 — Independent program and settlement review
- [ ] **Status:** TODO. **Depends:** P7-01.
- Scope: independent security review of Pinocchio program, protocol integration, token/ownership, settlement/recovery, funding/refunds and deployed configuration. Reviewer must be independent of implementation; agent self-review is not an audit.
- Acceptance: review findings tracked, critical/high findings resolved and retested, remaining risk explicitly accepted by authorized owner; no mainnet economy without review.

### P7-03 — Economic and legal release decisions
- [ ] **Status:** TODO. **Depends:** P6-10.
- Scope: approve final token name/ticker, max supply, allocation/vesting, mint/freeze/upgrade/admin authority, lock policy, fees and disclosures. Review token issuance/trading/payment, consumer protection and applicable jurisdictions with qualified counsel; review brand/trademark/domain (Blockfolk naming chosen, clearance pending).
- Acceptance: decisions recorded in GDG/TDD or approved ADR, legal review complete for intended release geography, launch restrictions enforced; no speculative income promises, paid wagering or assumption of automatic liquidity.

### P7-04 — Production deployment and operational runbook
- [ ] **Status:** TODO. **Depends:** P7-02, P7-03.
- Scope: verify target network/ER support, pin IDs/releases, reproducible SBF build, deployment authority/multisig or approved policy, frontend static hosting, RPC/provider capacity, monitoring, recovery, funded caller paths, emergency pause and migration procedures. Separate cluster assets and config.
- Acceptance: deployment rehearsal, backup/recovery using on-chain data only, tested incident runbook and rollback/migration constraints; no key exposure, no developer payer for players; alerts and funding thresholds documented.

### P7-05 — G7 and staged launch approval
- [ ] **Status:** TODO. **Depends:** P7-04.
- Scope: final G0–G7 review, actual production cost/compatibility, unresolved risk register, owner sign-off; define capped pilot and stop conditions before enabling real-value features. No automatic launch or minting based on checklist alone.
- Acceptance: all gates PASS, reviewer and owner approval recorded, final policy published, deployment authorized separately. If legal/security/settlement/performance incomplete, stay test-only. Production pilot expands only with measured capacity and safety.

## 12. Gate register

All gates below are **NOT RUN** on creation. Update using actual evidence only. Early probe success is not a full gate pass.

| Gate | Owner task | Required proof | Status |
| --- | --- | --- | --- |
| G0 | P0-08 | Pinned native/WASM/SBF compatibility and supported ER version | NOT RUN |
| G1 | P3-11 | Two independent funded wallets, session + chunk, offline refund, no developer charge | NOT RUN |
| G2 | P3-11 | Two real clients, consistent accepted actions and invalid action rejection | NOT RUN |
| G3 | P4-09 | Locked world actual payload finalized on Solana; close ER; exact restore | NOT RUN |
| G4 | P4-09 | Failure injection, exclusive lease, once-only receipts/refunds, no duplicate value | NOT RUN |
| G5 | P5-07 | 100 active players, target workload and bounded latency, no lost accepted update, capacity enforcement | NOT RUN |
| G6 | P5-07 | Production-like cost quote, payer/reserve/caller policy and funded cleanup | NOT RUN |
| G7 | P7-05 | Independent review, legal approval, final token/admin policy, runbook, release sign-off | NOT RUN |

Gate evidence record (copy for each run):

```yaml
gate: G0
status: NOT RUN # PASS / FAIL / NOT RUN
commit: null
executed_at: null
environment: null
versions: {}
commands: []
observed_results: []
logs_or_artifacts: []
limitations: []
blockers: []
reviewed_by: null
```

A native build is not browser smoke evidence. LiteSVM/Mollusk are useful for program logic, not substitutes for actual ER lifecycle. Testnet success is not proof of production price or capacity. Do not mark an unexecuted check PASS because generated source looks correct.

## 13. Cost checkpoints and product metrics

These are planning examples carried from TDD, not live prices. At reference 1 SOL = Rp1,025,000, ER formula `(data_bytes + 60) × 32 lamports` and 320-byte chunk assumption, 104 chunks require 0.00126464 SOL (~Rp1,296) of terrain-only refundable capital. Three 8,000-byte durable terrain pages with 64-byte headers and 128-byte overhead at the historical reference rate of 2,575 lamports/byte require 0.0632832 SOL (~Rp64,865). Two full staging banks can double that terrain allocation. Actual costs include metadata, sessions, inventory, vault, reserve, delegation, commit, protocol fees and retries. Use fresh quotes and actual measurements at P1/P5; do not make those estimates the price of World Lock.

| Metric | When | Rule |
| --- | --- | --- |
| New user total required SOL | P1, P3, P5, P6 | Measure maximum upfront balance and nonrefundable portion separately; 0.01 SOL remains hypothesis. |
| Active world capital | P1, P3, P5 | Lazy allocations and all 104 chunks, beneficiary/refund evidence. |
| Locked world capital | P4, P5 | Raw/compressed and staging high-water mark, not only average snapshot. |
| Save / reopen cost | P4, P5 | Measure per-account fee/commit quota, time and finalization reserve. |
| Developer-funded player fees | All phases | Zero in production architecture; developer pays own business overhead separately. |
| 100-player correctness | P5, P6 | No lost accepted update, duplicated credit, invalid admission or stale permission. |
| Gameplay retention and paid demand | P6 and approved pilot | Measure real cohorts; test economy activity is not cash revenue. |

## 14. Decision and blocker register

| ID | Open decision | Resolve before | Action if unresolved |
| --- | --- | --- | --- |
| D01 | Exact host/SBF/Bevy/Pinocchio/ER versions; WASM adapter | P0-08 | Pin compatible matrix; thin TS fallback allowed; block incompatible path. |
| D02 | User-funded sponsor, refund semantics and payer authorization | P1-08 | Revise funding design; no developer subsidy. |
| D03 | Authenticated ER-local payload → L1 | P1-08 | Compare persistent delegated pages/chunks; no off-chain state fallback. |
| D04 | Coupled inventory publication and recovery | P1-08 / P4-09 | Keep valuable assets fenced; disable unsupported actions. |
| D05 | Snapshot codec, actual commit limits, staging and autosave | P4-09 / P5-07 | Requote; adjust checkpoint policy within durability requirements. |
| D06 | Permission/overlap, crop and recipe rules | P2-05 / P6-02 | Obtain explicit design decision before implementation. |
| D07 | Production token amount/supply, escrow vs burn/fee, unlock/refund rights | P6-04 for test policy; P7-03 for production | No hardcoded example policy; keep irreversible actions disabled. |
| D08 | 100-player capacity, cost, provider constraints | P5-07 | Profile and retest; owner-approved revision only. |
| D09 | Keeper/caller incentives and offline recovery | P5-06 | Pending state instead of assumed automatic cleanup. |
| D10 | Legal review, brand clearance, admin and release authority | P7-05 | Test-only release; no real funds. |

If a critical path fails, stop downstream work, capture a reproducible failure, identify which requirement is impacted, propose alternatives with cost/security tradeoffs, and obtain owner approval for any requirement change. Do not hide a failure by switching to a centralized game server, subsidizing fees, changing engine/framework, removing persistent inventory or silently lowering the player cap.

## 15. Deferred scope

Not MVP: advanced combat/monsters, pets, guilds, deep recipe tree, large cosmetic collection, rare loot economy before security, governance, yield staking, NFT land standard, cross-chain support, conventional game server, off-chain authoritative indexer, dedicated native mobile release, speculative presale, paid wagering. Chat and advanced world discovery are optional after core lifecycle unless specifically required by approved GDG revision. A static frontend, monitoring and non-authoritative read cache may be used, but not as the source of game truth.

## 16. Coding-agent handoff

Start with P0-01. Use the actual repo state, not an assumption that earlier tasks were completed. The following prompt is reusable; replace the task ID only, and send one task per run.

```text
Implement only Blockfolk roadmap task P0-01 from ROADMAP.md.

First read GDG.md, TDD.md, ROADMAP.md and AGENTS.md if present.
Inspect the current repository and relevant pinned Arctis game/Bevy and
monorepo instructions. Verify all prerequisites and task acceptance criteria.
If a prerequisite is missing or there is a conflict, report the blocker.

Follow Rust-first Bevy + Pinocchio + MagicBlock architecture. Respect
composition/features/shared ownership, public contracts, lifecycle and the
no-off-chain-authority / no-developer-subsidy requirements. Do not implement
other roadmap tasks, add speculative scaffolding, or introduce real-value
assets. Use test environments only unless explicitly authorized otherwise.

Make the smallest coherent change. Run the relevant tests and checks for
the actual targets, record results and known limitations. Do not claim
untested native/WASM/SBF/ER behavior or mark a gate PASS without evidence.
Update task status only if its acceptance criteria are met.

Return: summary, files changed, commands/results, architecture review,
remaining blockers, and the next eligible task ID. Stop after this task.
```

### Initial work queue

- **Current task:** P0-01 — Synchronize baseline documents.
- **Next:** P0-02 — Install and pin Arctis references.
- **Then:** P0-03 — Bootstrap Cargo workspace.
- **First decisive proof:** P1-05/P1-06 — durable data and inventory settlement.
- **First playable release:** P2-10 (offline prototype, not on-chain alpha).
- **First online milestone:** P3-11 (two actual clients).
- **First persistent milestone:** P4-09.
- **First scale milestone:** P5-07 (100 players and cost evidence).
- **First external test alpha:** P6-09, test assets only.
- **Production:** P7-05 only with separate release authorization.

## 17. Revision history

| Version | Date | Change |
| --- | --- | --- |
| 0.1.0 | 2026-12-15 | Initial Blockfolk execution plan derived from GDG v0.2.0 and TDD v0.1.0; Arctis boundaries and gates preserved. All task/gate statuses unverified. |

No dependency versions, technical benchmarks, legal clearances, token allocations or calendar launch commitments have been independently established by this roadmap. It is an implementation plan, not evidence that the game or its protocol is production-ready.
