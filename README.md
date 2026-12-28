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

Offline preview is playable in native and browser builds (`P0-01..P0-05`, `P2-01..P2-10`): deterministic 100 × 60 two-layer world, fixed-point movement/collision, camera, inventory/hotbar, break/place and offline navigator. The web build fills the browser window, opens on an original pixel-art Growtopia-inspired main menu (Play Online -> Search World -> world, plus Options, About and UI-only Login) with sky/cloud backdrop, chunky beveled buttons, wood panels and a pixel HUD/hotbar, and has original procedurally generated background music plus break/place/jump/menu sound effects (WebAudio; native builds are silent). The player is 1 block tall (32 × 24 px); `PlayerMetadata` sets reach to 2 tiles up, 2 to each side and 2 down, drawn as faint per-tile cells with a bright hover highlight on the targeted tile inside reach (red when protected). Original pixel-art textures replace solid tiles: a parallax-free pixel-art sky backdrop (sun/clouds), border stonework, grass-topped dirt with rounded exposed edges, beveled rock chunks, and 4-frame animated lava; dirt/rock use 8-variant atlases and exposed-edge masks to avoid a repetitive grid. The player is a plain base original 32 × 32 px smooth cartoon character (same 1-tile height as the door; bald skin-toned base body wearing only white underwear, no shirt/trousers/hair/shoes) with animated idle/walk/jump/fall/action frames, facing flip, and a ground shadow. Progressive crack overlays show hit progress until a block breaks. Blocks take multiple hits (Dirt 3), break into idle-bobbing ground drops instead of going straight to the backpack, and Dirt can drop a Dirt Seed (10%, prototype chance) that is auto-collected when walked over. The starter backpack includes Dirt, Rock, Lava and 5 Dirt Seeds. The spawn point has a single-tile indestructible plain white door on the background layer behind the player at (50, 37), with an indestructible Minecraft-style bedrock block directly below it in the foreground at (50, 38); standing in front of the door (the door tile) and clicking it or pressing E leaves the world and returns to Search World; outside that tile clicking the door shows a hint instead. All other terrain (including the rest of the spawn platform) is breakable. The hotbar starts with a Hand slot on the left (also 0/H): both left and right click perform the active selection — Hand breaks/harvests (foreground first, then background when foreground is empty), while a block places and Dirt Seed plants. Seeds and crops live on the background layer behind the player, so the player walks in front of them; background tiles/crops are breakable/harvestable when the foreground tile is empty. With Dirt Seed selected, clicking an empty foreground/background tile directly above background Dirt plants it (consumes 1 seed); crops use original pixel-art sprout/growing/tree sprites and grow deterministically on 64 Hz simulation ticks through sprout → growing → mature (31s total). Hitting blocks plays per-material sounds on every hit and break (dirt, rock, lava, crops each have distinct hit/break WAV cues); failed actions show a brief HUD reason; the mouse wheel zooms the camera smoothly (0.65×–2.6×, default 1.2×) and hotbar slots (including Hand) are clickable as well as 0/H and 1–9 selectable. Breaking a mature crop yields 1 Dirt + 1 Dirt Seed; breaking an immature crop returns 1 Dirt Seed. Block and seed metadata live in `crates/game-core/src/metadata.rs` (`DIRT_BLOCK`: farmable, 3 hits, 8s inactivity restore, 31s seed growth, rarity 1; Growtopia Wiki reference). All items remain local test fixtures; nothing connects to Solana yet.

Smart-contract work is in progress: a minimal Pinocchio smoke program exists in `programs/game` (`P0-06`, not yet DONE) and deployed to a local validator; MagicBlock ER work (`P0-07..`, `P1`, `P3+`) is untouched. Gates G0–G7 are **NOT RUN**. No token, economy, deployment or audit exists.

## Controls

Main menu: click Play Online, Options or About; Login is UI only; Esc exits or closes a panel. Search World: type world name, Enter or click Enter World to enter, Back/Esc back to main menu. In world: WASD/Arrows move, Space/W jump, LMB or RMB uses the active selection, 1–9 select item slot, 0/H or click Hand slot selects Hand, click hotbar slots, click the spawn door to exit to Search World, scroll wheel zoom in/out, R reset preview, Esc back to Search World.

## Commands

```bash
cargo check --workspace
cargo test --workspace
cargo run -p blockfolk-game
cargo check -p blockfolk-game --target wasm32-unknown-unknown
trunk build
cargo web                         # trunk serve with watch + auto-reload on 0.0.0.0:8080
PORT=9000 cargo web               # custom port
cargo run -- --web                # same as cargo web
./scripts/serve-web.sh            # serve existing dist without watch
PORT=9000 ./scripts/serve-web.sh # custom port
cargo build-sbf --tools-version v1.59 --manifest-path programs/game/Cargo.toml
# default platform-tools v1.48 (rustc 1.84) cannot build pinocchio 0.12 / edition 2024; v1.59 succeeds
```

Serve for another device on the same network: run `./scripts/serve-web.sh`, then open `http://<this-machine-ip>:8080/` (for this machine: `http://192.168.100.145:8080/`). If the other device cannot connect, allow TCP port 8080 through the host firewall.

Browser smoke recorded 2026-12-15 with Trunk 0.22.2 and Playwright Chromium headless shell on Linux WebGL2/SwiftShader: refresh, resize, Enter/D keyboard input and menu→world transition passed. Initial debug WASM bundle was ~324 MB; release optimization not yet measured.
