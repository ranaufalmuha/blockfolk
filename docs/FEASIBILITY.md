# Blockfolk — MagicBlock / Solana Feasibility Notes (Roadmap phase C, P0-06/P1 input)

**Date:** 2026-12-28  
**Status:** Read-only research; no probe executed, no transactions sent, no gate passed.  
**Reference repo:** `/home/ifal/workspace/games/references/magicblock-examples` (read-only; not modified).  
**Method:** Direct source/manifest inspection, local toolchain checks, read-only HTTP GET/JSON-RPC health and crates.io metadata. No API names below are inferred beyond what was read.

## 1. Reference provenance

- `magicblock-examples` HEAD: `788f335995f744d69cb31c773ce261b9649957a4`, 2026-11-30 17:44:40 +0100, "feat: verify Hydra crank caller in crank-counter (#142)". GitHub API confirms same SHA/date.
- Last path commit for `counter`, `private-counter`, `session-keys`, `ephemeral-account-chats`, `gasless-starter`, `delegation-actions`, `oncurve-delegation`, `test-utils`, `magic-actions`: `432daa837b11cbd4a1a14b599f3786f02bb0f8ca`, 2026-11-26 18:44:25 +0530.
- Last path commit for `00-LEGACY_EXAMPLES/pinocchio-private-counter`: `3376663f33f7dd2293d3daa7914c310f708d1b6e`, 2026-11-18 12:14:55 +0530.
- `private-counter/pinocchio/Cargo.toml` pins `ephemeral-rollups-pinocchio` to git rev `d32189fea8b4ae48cbae1645dd26595c66b28edb` (GitHub API: 2026-05-18 15:45:52Z, "fix: remove solana program").
- `README.md` states examples run against Solana **devnet** and MagicBlock Ephemeral Rollups; Rust tests run in-process with `magicsvm` (not a validator).

## 2. Dependencies and compatibility with this repo

This repo pins `pinocchio = "=0.12.0"` (`Cargo.toml:32`) and forbids Anchor (`AGENTS.md`). Studied Pinocchio examples do **not** use Anchor.

| Example | Program deps (from Cargo.toml) | Test deps |
| --- | --- | --- |
| `counter/pinocchio` | `pinocchio 0.10` (`cpi`,`copy`), `pinocchio-log 0.5`, `pinocchio-system 0.5`, `ephemeral-rollups-pinocchio 0.16.2` | `solana-program 4.0.0`, `solana-program-test =3.0.2`, `magicsvm 0.3.1`, `ephemeral-rollups-sdk 0.14.4` (`modular-sdk`), `magicblock-delegation-program-api 3.0.0` |
| `private-counter/pinocchio` | `pinocchio 0.10.1`, `pinocchio-log 0.5.1`, `pinocchio-system 0.5`, `solana-address 2.6` (`syscalls`), `ephemeral-rollups-pinocchio` git rev `d32189f…` | `magicsvm 0.3.1`, `ephemeral-rollups-sdk 0.14.4` (`modular-sdk`,`access-control`) |
| `00-LEGACY_EXAMPLES/pinocchio-private-counter` | `pinocchio 0.10.1`, `pinocchio-log 0.5`, `pinocchio-system 0.5`, `ephemeral-rollups-pinocchio 0.16.2` | TS tests `@magicblock-labs/ephemeral-rollups-sdk 0.14.3`, `kit 0.14.3` |
| `session-keys`, `ephemeral-account-chats`, `delegation-actions`, `magic-actions`, `gasless-starter`, `counter/anchor`, `private-counter/anchor` | Anchor-only: `anchor-lang 1.0.2`, `ephemeral-rollups-sdk 0.16.2` (`features=["anchor"]`); `Anchor.toml anchor_version = "1.0.2"` | `ephemeral-rollups-sdk 0.16.2` or `0.14.4`, `magicsvm 0.3.1` |
| `oncurve-delegation/client` | No program; client-side delegations | `dlp_api` (`magicblock-delegation-program-api 3.0.0`), `ephemeral-rollups-sdk 0.14.4`, `magicsvm 0.3.1` |
| `test-utils/rust` | Library: `magicsvm 0.3.1`, `ephemeral-rollups-sdk 0.16.2` optional (`anchor` feature pulls `anchor-lang`) | — |

**Compatibility finding (blocker for current pin):** crates.io metadata (fetched 2026-12-28) shows latest `ephemeral-rollups-pinocchio 0.20.2` requires `pinocchio ^0.11`; `0.16.2` requires `pinocchio ^0.10`. `^0.11` does not accept `0.12.0`. Cargo can resolve two different `pinocchio` 0.x versions in parallel, but SDK APIs take `pinocchio::AccountView` / `Address` types from its own version, so interop with repo's `pinocchio 0.12.0` is not expected without an SDK release targeting 0.12 or aligning repo to the SDK's supported pinocchio (`0.11` with SDK `0.20.2`, unverified). No Anchor-free Pinocchio session/ephemeral-account example exists in the reference.

Other toolchain observations: examples use Rust `edition = "2021"`; repo workspace uses `edition = "2024"`, while local SBF platform-tools v1.48 ships `rustc 1.84.1` (edition 2024 requires Rust 1.85+). Example READMEs list Solana 3.1.9; local CLI is 2.3.13. Example test crates use `solana-program 4.x` / `solana-* 3–4`, not verified against Solana 2.3.13 SBF toolchain.

## 3. Delegation / Ephemeral Account lifecycle actually demonstrated

### Ephemeral Rollups (delegation of owned accounts) — shown, Pinocchio-compatible pattern

From `counter/pinocchio/src/{entrypoint.rs,processor.rs}` and test `counter/pinocchio/tests-magicsvm-rs/tests/magicsvm.rs`:

- Instructions (8-byte discriminators): `InitializeCounter`, `IncreaseCounter`, `Delegate`, `CommitAndUndelegate`, `Commit`, `IncrementAndCommit`, `IncrementAndUndelegate`, `UndelegationCallback` (`[196,28,41,206,48,37,51,167]`).
- Init: program PDA `[b"counter", initializer]`, `CreateAccount` owned by program, funded from payer (includes extra `ephemeral_rent` in private-counter example).
- Delegate: owner program signs PDA seeds and calls `ephemeral_rollups_pinocchio::instruction::delegate_account` with accounts `[payer, pda, owner_program, delegation_buffer, delegation_record, delegation_metadata, system_program]`, `DelegateConfig { validator, .. }`. PDAs: buffer = `[b"buffer", delegated]` under owner program; record = `[b"delegation", delegated]` and metadata = `[b"delegation-metadata", delegated]` under `DELEGATION_PROGRAM_ID`. After delegation, test asserts account owner = `DELEGATION_PROGRAM_ID`.
- ER mutate: same program instruction executed against `TransactionTarget::Ephemeral`.
- Commit: `MagicIntentBundleBuilder::new(payer, magic_context, magic_program).commit(&[counter]).build_and_invoke(...)`; commit+undelegate analogous. Accounts: `[payer(signer), counter, MAGIC_PROGRAM_ID, MAGIC_CONTEXT_ID]`.
- Undelegation callback: delegation program invokes program with `[delegated, buffer, payer, system_program, ..]`; handler calls SDK `undelegate(delegated_acc, program_id, buffer_acc, payer, ix_data)`. After commit+undelegate test asserts owner returns to program and L1 data updated.
- `private-counter/pinocchio` adds Magic permission ACL via `ephemeral_rollups_pinocchio::acl`: `CreateEphemeralPermission`, `UpdateEphemeralPermission`, `CloseEphemeralPermission`, accounts `[authority/payer, counter, PERMISSION_PROGRAM_ID, permission PDA, MAGIC_PROGRAM_ID, EPHEMERAL_VAULT_ID]`; `Member { flags: AUTHORITY|TX_LOGS, pubkey }`, `is_private: true`; test asserts unauthorized/anonymous viewers cannot read private counter on ER. This is privacy/view permission, not ER→L1 copy.

**Not shown in local refs:** explicit close/refund of a delegated account or delegation buffer/rent; offline refund; ER→L1 "authenticated copy" beyond the Magic program's commit of a delegated account; finality/authentication proof of commit (MagicSVM is a simulator). No example inspects or proves commit receipt/auth semantics.

### Ephemeral Accounts — separate feature, Anchor-only in refs

`ephemeral-account-chats/anchor` is the only local demonstration. Program `ephemeral-account-chats` uses `#[ephemeral_accounts]` from `ephemeral-rollups-sdk` (Anchor macros) on `CreateConversation`, `ExtendConversation`, `CloseConversation`; account attrs `eph`, `sponsor`, plus manual `vault: EPHEMERAL_VAULT_ID` and `magic_program` accounts (see `instructions/create_conversation.rs`, tests lines ~119–160). Calls `create_ephemeral_conversation(size)`, `resize_ephemeral_conversation(size)`, `close_ephemeral_conversation()`. Conversations exist **only on ER target** in MagicSVM test; they are resized/appended/closed there and never committed to L1. Profiles are ordinary owned accounts, created on L1, delegated, committed/undelegated back. `gasless-starter` uses ER-delegated ATAs/PDAs, not Ephemeral Accounts.

**Not shown in local refs:** Pinocchio support for Ephemeral Accounts; self-funded Ephemeral Accounts (example uses a sponsor account); ER→L1 authenticated copy or commit of Ephemeral Accounts; refund/close recipient semantics for ephemeral account rent. P1-03/P1-04/P1-05 cannot be assumed supported from these examples.

## 4. Session authorization

`session-keys/anchor` (Anchor-only, `session-keys = "3.1.1"` from Gum Program Library): session is a separate on-chain program account `SessionTokenV2`; program guards handlers with `#[session_auth_or(condition, SessionError::InvalidToken)]` or manual check. Test (`tests-magicsvm-rs/tests/magicsvm.rs`) creates `CreateSessionV2 { top_up: Some(true), valid_until: Some(now+3600), lamports }` with PDA `[SessionTokenV2::SEED_PREFIX, target_program, session_signer, authority]` owned by `session_keys::ID`; session signer then calls increment/delegate/commit/undelegate on both base and ER; `RevokeSessionV2` closes the token PDA (test asserts account gone). Target-program scoping is in the PDA seeds. Expiry field is set and clock sysvar is adjusted in setup, but the test does **not** assert an expired-session rejection; permissions/limits beyond target program + expiry are not demonstrated. Client README references `SessionTokenManager` from `@magicblock-labs/gum-sdk`.

**Pinocchio applicability:** no Pinocchio session-key example or Pinocchio-compatible session crate found. The check is on-chain account/field verification (token PDA ownership, fields, expiry, signer), so a Pinocchio port may be possible, but would require reading Gum session program account layout and reimplementing auth; not proven here. Requirement "session cannot transfer token/ownership or withdraw funds" is not tested in the reference.

## 5. Local environment feasibility (this machine)

- `magicblock-validator`: not on `PATH`; no crate named `magicblock-validator` returned by crates.io search (2026-12-28). No local ER validator available.
- Solana CLI: `/home/ifal/.local/bin/solana`, `solana-cli 2.3.13`. `cargo-build-sbf` exists at `/home/ifal/.local/share/solana/install/active_release/bin/cargo-build-sbf` (`solana-cargo-build-sbf` command not present). `cargo-build-sbf --version`: `solana-cargo-build-sbf 2.3.13`, `platform-tools v1.48`, `rustc 1.84.1`.
- Host: `rustc 1.99.1`, `cargo 1.99.1`; rustup toolchains include `1.84`, `1.89.0`, `1.94.0`, `1.97.1`, `1.99.1`, `1.100.1`.
- Network checks (read-only, no funds/tx): POST `getHealth` to `https://api.devnet.solana.com` → HTTP 200; POST `getHealth` to `https://devnet-as.magicblock.app` (endpoint from `gasless-starter/anchor/app/src/lib/config.ts`; validator `MAS1Dt9qreoRMQ14YQuhg8UTZMMzDdKhmkZMECCzk57`) → HTTP 200. crates.io API reachable. `cargo info ephemeral-rollups-pinocchio` printed only `Downloaded 1 packages`; crate metadata obtained via crates.io HTTP API instead.
- No `magicblock-validator` install attempted; devnet health does not prove delegation/ER behavior works with this repo's toolchain.
- Follow-up 2026-12-28: `solana-test-validator 2.3.13` panics on default ports here because gossip port 8000 is already in use by a host service; with `--rpc-port 18899 --gossip-port 18000 --faucet-port 19900 --dynamic-port-range 18100-18200` it starts and the P0-06 SBF artifact deploys (`target/deploy/game_program.so`, 10696 bytes). No instruction invocation was sent yet.

## 6. Smallest concrete P1 probe plan and critical risks

Probe order (each step must produce recorded output; no production code assumed beyond `programs/game`):

1. **Dependency compatibility spike (first, before P1):** choose a `pinocchio` / `ephemeral-rollups-pinocchio` pair supported by crates.io; latest `0.20.2` expects `pinocchio ^0.11`, so either downgrade/align repo pin or wait for 0.12 support. Check build with `cargo build-sbf --manifest-path programs/game/Cargo.toml` using edition 2021 (platform-tools rustc 1.84.1). Until then, importing `ephemeral_rollups_pinocchio` against `pinocchio = "=0.12.0"` should be expected to fail type checks.
2. **P0-06/P1-01:** build minimal Pinocchio probe `.so`, deploy to a MagicBlock-supported local or devnet environment with actual `magicblock-validator` (obtain and pin binary; absent locally), verify base vs ER routing. Suggested local test analogue is the `counter/pinocchio` lifecycle: initialize → increment → delegate (PDA seed + validator) → ER increment → commit → ER increment → commit+undelegate → read L1. Use `tests-rs` style host harness only for unit validation; MagicSVM (`magicsvm 0.3.1`) is simulation, not P1 acceptance.
3. **P1-02:** do not import Anchor session macros. Either build a minimal Pinocchio session account with explicit expiry/revoke/target-program binding or port checks against Gum `SessionTokenV2` layout (needs account-layout verification). Two independent wallets must pay their own fees; record lamport deltas.
4. **P1-03/P1-04:** establish what an "Ephemeral Account" is without Anchor `#[ephemeral_accounts]`: no Pinocchio example exists. Probe must determine whether supported via SDK/CPI or devnet feature; do not assume create/sponsor/close/refund semantics from Anchor example. Earnings/refund to sponsor or canonical beneficiary is not demonstrated in refs.
5. **P1-05:** test whether a delegated account can write tile bytes to a persistent delegated page and commit; do not assume Ephemeral Accounts can commit to L1. Reference only shows Magic intent commit for delegated owned accounts. Need explicit proof of payload origin/finality (not just MagicSVM state); if unsupported, record blocker per roadmap D03.

Critical risks/open questions:
- **Pinocchio/SDK version gap:** no crates.io `ephemeral-rollups-pinocchio` release accepts pinocchio 0.12.0 (latest 0.20.2 requires ^0.11).
- **No local validator:** `magicblock-validator` missing; local/devnet ER proof is not currently reproducible on this machine without acquiring binary. Devnet endpoints reachable only says RPC health, not feature support.
- **Toolchain mismatch:** examples target Solana 3.1.9 / Rust 1.89; local CLI 2.3.13 and SBF rustc 1.84.1; workspace edition 2024 cannot compile under platform-tools rustc 1.84.1 unless SBF crates use edition 2021.
- **Ephemeral Accounts semantics unknown for Pinocchio:** no Pinocchio or non-Anchor implementation; self-funded accounts, sponsor role, refunds and ER→L1 copy unproven.
- **Session library Anchor-only:** Gum `session-keys 3.1.1` integration via Anchor macros; expiry failure and privilege limits not tested in reference.
- **No cost/finality evidence:** no rent/commit/close/undelegation cost numbers, no commit cap data, no authenticated-copy or recovery test exists in local refs; MagicSVM tests cannot be cited as runtime/G1/G3/G4 proof.
