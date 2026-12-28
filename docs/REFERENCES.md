# Reference Repository Analysis

Read-only inspection of `/home/ifal/workspace/games/references` (verified from source, not README claims). Blockfolk is Rust/Bevy/Pinocchio; reference code must not be copied, translated or vendored into Blockfolk, and reference assets must not be reused.

## 1. Growtopia-Clone-Unity (Unity/C#, Mirror, Firebase)

**License:** no `LICENSE`/`COPYING` file in repo (inspected tree) — all rights reserved by default. Do not reuse.

**Actually implemented**
- Movement: `Player/Playbox.cs` — `Rigidbody2D.velocity = (h, v) * speed` (top-down style, `speed = 5`, `jumpForce = 10` unused); no gravity/jump/collision logic; client sends `CmdMovePlayer` to server.
- Camera: `Camera/CameraFollow.cs` — per-frame `Vector3.Lerp` toward local player (`smoothSpeed = 0.125`), finds local player by polling `NetworkIdentity` every 1s.
- Tile rendering: Unity `Tilemap` + `Tile` from `BlockData.tile()` (`Block/BlockData.cs`). `BlockSprites` defines 9 neighbour slots (Original, TopLeft..BottomRight) but **no autotiling code exists**: `Blocks.cs` only sets `spriteRenderer.sprite = blockData.blockSprites.Original`; `CheckCondition()` is empty. `Tilemaps.cs` is an unused stub.
- Block interaction: `Playbox.BuildBlock` — click -> world cell, client checks Chebyshev grid distance `<= 5` and target empty, 0.3s delay, then `[Command] CmdBuildBlock` -> `[ClientRpc] RpcBuildBlock` -> `tilemap.SetTile`. **No server-side validation** (distance, inventory, bounds, ownership) and no block removal/harvest.
- Inventory/items: `UI/Inventory.cs` — fixed slots, sorts occupied by `rarity`; `UI/InventorySlot.cs` selects or wears items (Block/Lock/Wearable, Face/Chest/Back/Hair); `Block/BlockData.cs` ScriptableObject fields: itemType, blockName, amount, blockCondition, sprites, rarity, isSolid, isBackground, wear data. `UI/ItemsDict.cs` has only 3 hardcoded entries (placeholder). No crafting, no item consumption on place.
- Multiplayer: Mirror `Command`/`ClientRpc` for move, place, name, chat (`UI/LogUI.cs`), cosmetics. `NetworkHandler.cs` + Firebase Auth/Storage for login and JSON profile (stores plaintext password in Storage and `PlayerPrefs` — do not imitate). Host/join by IP via Mirror NetworkManager (`TryToJoinOrHost` starts client, falls back to host after 3s).
- **Not implemented:** farming/planting/growth, trading, world lock gameplay, world ownership/permissions, background-layer placement, drop/pickup, physics character controller.
- Room UI: `UI/RoomUI.cs` and `UI/Loby.cs` are button-to-`NetworkManager` stubs only; `Server/ServerRequest.cs` has placeholder `FindPlayerObject` returning `null`.
- Assets live as Unity `.meta`/prefabs/ScriptableObjects outside the inspected `.cs` files; none are reusable.

## 2. growtopia-world-planner (dependency-free JS/canvas)

**License:** MIT (© 2026 Muhammad Fatih) covers original source only. `THIRD_PARTY_NOTICES.md`: `assets/`, `presets/`, `js/planner/data.js` are Growtopia content (Ubisoft rights, mirrored for local planner use) — **not** MIT; do not copy into Blockfolk.

**Actually implemented** (`app.js`, 1183 lines; `js/planner/data.js`, ~9.5k-line item catalog)
- Editor only — no gameplay, player, physics, inventory or network logic.
- World model: 100×60 (`TILE_SIZE = 32`), three `Map` layers `foreground`, `background`, `water` (`getLayerForItem` from item `cat`/metadata).
- Rendering: `drawTile` draws 32px cells from sprite sheets (`assets/tiles_page1..10.png`, `water.png`, `fire.png`, `paint.png`) using `item.file`, `item.x/y` grid offsets, `imageSmoothingEnabled = false`. Draw order: background (alpha 0.92), foreground (1.0), water (0.78); weather PNG behind canvas (`setWeather`), 15 weather presets in `index.html`.
- Autotiling: `getVariantOffset` picks frame by `item.spread` class using same-name neighbours on the same layer — `spread 2`: 8-neighbour blob lookup (`blobVariant`, full 47-case table); `3/8`: horizontal strip; `4/9`: vertical/edge; `5`: 4-neighbour cross (`crossVariant`); `6`: 4 hash variants; `7`: top/side/bottom; default no variant. Neighbour connectivity is exact-name equality.
- Tooling: place/erase, rectangle fill, grid, zoom, pan, undo/redo (40 snapshots), block count, PNG export, color-category filters, autosave, WebMCP agent tools (`agentSearchItems`, `inspect-world`, `place-world-blocks`).
- World file format: text `.gtworld` (`%cernworldplanner`, `weather=`, `fg=`, `bg=`, `water=` row lines), 9 presets under `presets/`.
- Item metadata (`js/planner/data.js`): `{spread, file, cat, col, x, y, priority}`; `spread` selects the autotile class; `cat` selects layer (`Water` -> liquid, `*Background*` -> background).
- `assets/` has 41 PNG files: 10 tile pages, weather backgrounds (`sunny`, `night`, `rainy`, ...), `water.png`, `fire.png`, `paint.png`. No gameplay sprites beyond tiles.
- UI chrome: `index.html`/`styles.css` drawer, tool buttons, search/filter inventory, count dialog, confirm dialog.
- WebMCP: `webmcp-adapter.js` + `docs/WEBMCP_SETUP_ID.md`; unrelated to Blockfolk gameplay.

## 3. Gurotopia (C++ Growtopia private-server emulator, ENet + MariaDB)

**License:** Apache-2.0. Server emulator for the proprietary Growtopia client; item database decoded from proprietary `items.dat` (`include/database/items.cpp`). Code is Apache-licensed but tightly coupled to Growtopia protocol; concepts only.

**Actually implemented**
- World model: `include/database/world.hpp` — 100×60 flat `blocks` (`foreground u16, background u16, state[4], hits[2]`), `tile_locks`, `trees`, doors/signs/objects, `owner`, `access`, `access_offers`, `is_public`, `lock_state`, `minimum_entry_level`, `world_timer`, `spawn`. Persisted to MariaDB blob (`world.cpp` save/load).
- Movement: `include/gamePacket/movement.cpp` — trusts client position after finite/range check (0..100×32, 0..60×32); applies lava damage and respawn; no physics simulation server-side.
- Tile interaction: `include/gamePacket/tile_change.cpp` — punch/place/wrench; validates bounds and Chebyshev reach `<= 6` (moderators bypass). Enforces permissions before mutation: punch -> `world->can_break`, place/wrench -> `world->can_place`; punching a lock reports owner/access/public. Seeds: `type::SEED` place records `tree(now, fruit 1..2)`; punch harvests when `now - tree.tick >= item.tick`, dropping `id - 1` × `RandomRange(1, fruit*3)`; punching a seed with wrong item blocked. Growth is checked lazily on punch by elapsed real time (`ticks()`), no background growth tick.
- Permissions/world lock: `world.cpp` `tile_owner_id`, `tile_is_public`, `has_access`, `can_break`, `can_place`, `can_place_lock`, `can_place_world_lock`; world locks own whole world (`how many locks -> world.owner`), small/big/huge/builder locks (ids 202/204/206/4994) own an area (`tile_lock` with `tiles[]`, `flags`, `ignore_empty_air`, `air_only`, `builder_only`, `restrict_admins`). `include/action/dialog_return/lock_edit.cpp`: owner/role check, public/private toggle broadcast, entry level clamp 1..125, admin add creates an **offer** that the target must accept by wrenching themselves (`wrench.cpp`), admin remove checkbox, `Reapply` recomputes locked tiles.
- Trading: `include/database/trade.cpp` — in-memory `session{world, a, b}` between two players in same world; `validate_offers` (count 1..200, item exists, not FIST/WRENCH/`CAT_UNTRADEABLE`, inventory has count), `can_apply_swap` simulates stacks before commit (respects 200 stack cap and `slot_size`, rejects overflow); changes reset both `accepted` flags; confirm dialog shows give/receive lists; swap updates inventory + DB, unequips traded worn clothing; sessions close/cancel when either player leaves world or disconnects. Actions in `include/action/trade_started.cpp`, `trade_accept.cpp`, `trade_cancel.cpp`, `dialog_return/trade_item.cpp`.
- World validation/entry: `include/action/validate_world.cpp` (name <= 24 chars, alnum); `wrench.cpp` dialogs expose access list and world settings.
- Broadcasts: `send_tile_update` / `broadcast_tile_update` serialize per-tile state including lock owner/access list for lock tiles and tree tick/fruit for seed tiles (`world.cpp` around lines 840–880, 1100–1125, 1325–1350).
- Persistence: world blocks/locks/trees stored as blobs in MariaDB (`database.cpp` schema, `peer.cpp` `UPDATE peer SET inventory = ?` blob); world state cached in memory `worlds`.
- Not implemented / out of scope for Blockfolk: client rendering, physics prediction, off-chain MariaDB authority, Growtopia wire protocol, free-form dialog markup.
- Notable safety gaps not to copy: movement does not verify server-side collision; seed growth only advances on punch; trading lives in process memory; no verification of client movement against terrain.

## 4. Current Blockfolk offline slice (for gap comparison)

Implemented (offline-only): deterministic world (`crates/game-core/src/world.rs`, 100×60, fg+bg layers, protected border, single-tile background spawn door + indestructible bedrock below), movement/jump/AABB collision 64 Hz (`movement.rs`), break/hit progress with inactivity decay, 1-hit crop harvest, dirt-only seed planting + tick-based 3-stage growth (`rules.rs`, `metadata.rs`, `world.rs`), 9-slot inventory stacks of 99 (`inventory.rs`), `TileChange` wire codec (`crates/game-protocol`), Bevy presentation `apps/game/src/features/world/presentation.rs` (dirt/rock atlases with edge masks and 8 variants, lava atlas 4 frames × 16 masks, pixel-art sky backdrop, grass detail, pixel-art crop sprites, crack overlays), animated plain 32×32 base cartoon character (white underwear only) + shadow + clamped scroll-zoom camera (`features/player/plugin.rs`), clickable Hand + item hotbar UI (`features/inventory/plugin.rs`), unified LMB/RMB active-selection action; background-layer seeded/crops (`rules.rs`). Starting inventory: Dirt, Rock, Lava, and 5 Dirt Seeds (seed added for immediate farming playtest).

**Not present:** permissions/world lock/ownership, trading, second actor, camera smoothing, multiplayer/on-chain gameplay. (Ground drops exist and auto-collect when walked over; rock/lava use edge masks, not full 8-direction connectivity autotiling.)

**Offline flow today:** spawn at `SPAWN_X/Y` (50, 38), walk/jump, select hotbar slot, click reachable fg/bg tile to hit (3 hits Dirt, 4 Rock, 3 Lava, 1 crop), breaks return `BreakDrop`; mature crop yields Dirt + Dirt Seed, immature yields seed only; Dirt break has 10% seed roll via deterministic `world.seed` hash; planting needs selected seed + empty fg tile above Dirt; growth driven by `WorldState::tick` in `FixedUpdate` 64 Hz.

## 5. Ranked next steps for the offline slice

1. **Permission model in `game-core`** (farming/trading/ownership dependency). Add pure `WorldPermissions { owner: Option<u64>, access: Vec<u64>, public: bool }` (Gurotopia's minimal shape) plus `can_break/can_place(actor, x, y)`; call it from `validate_target` in `rules.rs` (currently only `is_protected` border/spawn). Offline actor = local player id; unlocked public world behaves as today. Adds no ECS coupling and is testable in `game-core`.
2. **Seed accessibility for farming**. `InventoryState::default()` lacks Dirt Seed; seed only drops at 10% per dirt break. Add a small starting seed stack (e.g. 5) so planting/growth/harvest is playable immediately. One-line change in `features/inventory/plugin.rs`, no rule change.
3. **Tile rendering: 8-neighbour autotile + real crop sprites**. Current dirt mask uses 4-neighbour air exposure (`dirt_exposure_mask`), not connectivity; rock has no edge mask/lava no edge mask. Extend to the planner's 8-neighbour blob idea (own art, 47-variant class in `app.js blobVariant`) if art budget allows, or at least add diagonal variants; invalidate diagonal neighbours too in `WorldState::mark_tile_changed` (currently 5 cells only). Replace crop `Sprite::from_color` rectangles in `presentation.rs` with 3 stage PNGs under `assets/textures/features/world/`.
4. **Inventory stack swap helper for future trading**. Add atomic `Inventory::swap_offers`-style validation (Gurotopia `can_apply_swap`/`validate_offers` pattern: simulate give/receive against stack cap and slot count before mutating). Only meaningful once a second actor exists; do not build trade UI yet.
5. **Camera smoothing**. `features/player/plugin.rs follow_camera` snaps to clamped target; a small exponential lerp (Unity `CameraFollow` precedent) is a cheap feel improvement, optional.
