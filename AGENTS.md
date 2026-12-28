# Agent instructions — Blockfolk

Blockfolk is a fully on-chain 2D multiplayer sandbox. Read `docs/GDG.md` for product behavior (v0.2.0), `docs/TDD.md` for implementation constraints (v0.1.0), and `docs/ROADMAP.md` for task order and evidence. Precedence: GDG owns product behavior and player cost; TDD owns technical implementation; ROADMAP orders work; this file defines agent workflow. If documents conflict on product behavior or player cost, stop and ask; never silently substitute.

## Architecture

Arctis Game Architecture is the primary structure standard. Pinned source: `ranaufalmuha/arctis-skills@16ac02d736097ca9cf23a6a8e44c41b1b3b632e8` (`skills/architecture/game`, `skills/architecture/monorepo`). The skills are architecture guidance, not an executable validator.

### Arctis reference pin

- Repository: `https://github.com/ranaufalmuha/arctis-skills.git`
- Revision: `16ac02d736097ca9cf23a6a8e44c41b1b3b632e8` (verified equal to upstream `main` on 2026-12-15)
- Reproduce: `git clone https://github.com/ranaufalmuha/arctis-skills.git /tmp/arctis-skills && git -C /tmp/arctis-skills checkout 16ac02d736097ca9cf23a6a8e44c41b1b3b632e8`
- Local agent skills checked: no `arctis` game/monorepo skill installed under `~/.claude/skills`; instantiated Unity-only game skills are not applicable to this Bevy project.
- Files reviewed: `skills/architecture/game/SKILL.md` and references `structure`, `boundaries`, `lifecycle`, `assets`, `testing`, `multiplayer`, `enforcement`, `engines/bevy`; `skills/architecture/monorepo/SKILL.md`; `templates/AGENTS.md`.
- No bundled executable game-architecture validator exists. Validation is Cargo checks/tests, Bevy runtime smoke, WASM/SBF builds and manual review; none proves ECS writer ownership, schedule order or asset paths.

Applied boundary rules:

| Consumer | Allowed | Forbidden |
| --- | --- | --- |
| Composition | Feature public entrypoints/contracts, shared, engine bootstrap | Feature internals, gameplay rules |
| Feature gameplay | Own rules/contracts, shared, engine simulation, declared cross-feature contracts | Presentation, concrete adapters, composition, another feature's internals |
| Feature presentation | Own commands/read models, shared, rendering/audio/UI | Authoritative state mutation or storage access |
| Feature infrastructure | Own contracts, shared, transport/storage/platform APIs | Gameplay decisions, composition |
| Feature contracts | Stable value types, shared, justified engine types | Implementation, composition, presentation |
| Shared | Shared and engine primitives | Features or composition |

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
cargo build-sbf --tools-version v1.59 --manifest-path programs/game/Cargo.toml
```

Report each check as passed, failed or not run with the reason. Program builds require the Solana platform tools; v1.59 is the verified platform-tools version for `pinocchio 0.12` (bundled v1.48 / rustc 1.84 fails). Browser checks require `wasm32-unknown-unknown`.

## Status

Offline prefix `P0-01..P0-05` and `P2-01..P2-10` are implemented as an offline-only Bevy preview (including prototype Dirt Seed planting/growth/harvest); `P0-06` is in progress (minimal Pinocchio smoke program + native tests + SBF build/deploy evidence). MagicBlock/on-chain gameplay (`P1`, `P3+`) is deferred. No gate has been executed or passed. `Cargo.lock` is generated and tracked; review dependency changes.
