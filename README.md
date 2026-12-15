# Blockfolk

Fully on-chain 2D multiplayer sandbox. Bevy client, Pinocchio program on Solana, MagicBlock ephemeral rollups for active world authority.

- Product: [docs/GDG.md](./docs/GDG.md)
- Technical design: [docs/TDD.md](./docs/TDD.md)
- Roadmap: [docs/ROADMAP.md](./docs/ROADMAP.md)
- Agent rules: [AGENTS.md](./AGENTS.md)

## Layout

```text
apps/game/          Bevy client (composition / features / shared)
crates/game-protocol versioned constants and wire types
crates/game-core    deterministic rules shared by client and program
programs/game       Pinocchio Solana program
```

Structure follows Arctis Game Architecture (`ranaufalmuha/arctis-skills@16ac02d`). Folders are added only when occupied.

## Status

Phase 0 only: workspace initialized, dependencies pinned (`bevy = 0.20.1`, `pinocchio = 0.12.0`), minimal native client and program entrypoint. Feasibility gates G0–G7 are **NOT RUN**. No token, economy, deployment or audit exists.

## Commands

```bash
cargo check --workspace
cargo test --workspace
cargo run -p blockfolk-game
cargo check -p blockfolk-game --target wasm32-unknown-unknown
cargo build-sbf --manifest-path programs/game/Cargo.toml
```
