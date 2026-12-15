# Agent instructions — Blockfolk

Blockfolk is a fully on-chain 2D multiplayer sandbox. Read `docs/GDG.md` for product behavior (v0.2.0), `docs/TDD.md` for implementation constraints (v0.1.0), and `docs/ROADMAP.md` for task order and evidence. Precedence: GDG owns product behavior and player cost; TDD owns technical implementation; ROADMAP orders work; this file defines agent workflow. If documents conflict on product behavior or player cost, stop and ask; never silently substitute.

## Architecture

Arctis Game Architecture is the primary structure standard. Pinned source: `ranaufalmuha/arctis-skills@16ac02d736097ca9cf23a6a8e44c41b1b3b632e8` (`skills/architecture/game`, `skills/architecture/monorepo`). The skills are architecture guidance, not an executable validator.

- Composition connects features: `apps/game/src/composition/`.
- Features own gameplay, state, presentation and adapters: `apps/game/src/features/<name>/`.
- Shared holds only feature-independent primitives with real consumers: `apps/game/src/shared/`.
- Feature assets live under `apps/game/assets/<asset_type>/features/<name>/`; shared assets under `<asset_type>/shared/`.
- Shared protocol/core: `crates/game-protocol`, `crates/game-core`.
- Solana program: `programs/game/`.
- Create folders only when the first real file exists. Do not scaffold empty subsystems.
- Cross-feature access uses declared public contracts, never internals. Keep edges acyclic. Shared never imports features or composition. No global event bus, manager, repository or service layer.

Rust visibility protects code boundaries; it does not prove ECS write ownership, schedule order or asset paths. Declare the authoritative writer for every piece of game state. Presentation reads observations and emits intents. Network/persistence adapters do not own gameplay rules.

## Non-negotiable implementation constraints

- Rust workspace; Bevy client; Pinocchio program; Solana L1 plus MagicBlock ER.
- No Anchor/IDL, Phaser, React game logic, off-chain authoritative database or object storage.
- No developer-funded player transaction, storage, delegation or settlement.
- Web browser first; native desktop for development. Shared deterministic rules across client and program.
- No real-value economy before settlement, security, cost and load gates pass.
- Do not treat local SVM tests, native builds or static review as MagicBlock/browser/runtime proof.

## Commands

```bash
cargo fmt --all -- --check
cargo check --workspace
cargo test --workspace
cargo check -p blockfolk-game --target wasm32-unknown-unknown
cargo build-sbf --manifest-path programs/game/Cargo.toml
```

Report each check as passed, failed or not run with the reason. Program builds require the Solana platform tools; browser checks require `wasm32-unknown-unknown`.

## Status

Phase 0: workspace, toolchain pin, minimal native Bevy app and minimal Pinocchio program. No gate has been executed or passed. `Cargo.lock` is generated and tracked; review dependency changes.
