# NFT Staking Core

[![CI](https://github.com/kevgathuku/nft-staking-core/actions/workflows/ci.yml/badge.svg)](https://github.com/kevgathuku/nft-staking-core/actions/workflows/ci.yml)

This program implements an NFT staking contract built with Anchor, leveraging the Metaplex Core plugins `Attribute` and `FreezeDelegate`. This example showcases how to manage staking data directly on the asset, without storing it in PDAs.

---

## How it works

The program allows users to stake their Core NFTs in a non-custodial way and for a configurable minimum period. When unstaking, rewards are calculated based on how long the NFT was staked and minted to the user's token account.

The staking state is stored directly on the NFT using the **Attribute Plugin**, and the NFT is locked using the **FreezeDelegate Plugin**.

---

## Plugins

### FreezeDelegate Plugin

The **FreezeDelegate Plugin** is an **owner-managed plugin** that allows a delegate to freeze and thaw an asset. While frozen, the asset cannot be transferred. Freezing is as simple as toggling a boolean in the plugin data.

When staking, the plugin is added (or updated if it already exists from a previous stake cycle) and the asset is frozen. On unstake, the asset is unfreezed.

### Attribute Plugin

The **Attribute Plugin** is an **authority-managed plugin** that stores key-value pairs directly on the asset, on-chain. This allows programs to read and write traits without touching off-chain metadata.

This program uses two attributes on each NFT:

- `staked` — `"true"` when the NFT is currently staked, `"false"` otherwise
- `staked_at` — the Unix timestamp when the NFT was staked (reset to `"0"` on unstake)

And one attribute on the collection itself:

- `total_staked` — the number of NFTs currently staked in the collection

---

## Program State

The `Config` account is a PDA scoped to each collection and holds the staking configuration:

```rust
#[account]
pub struct Config {
    pub points_per_stake: u32,  // reward tokens earned per day
    pub freeze_period: u8,      // minimum days before unstaking is allowed
    pub rewards_bump: u8,
    pub config_bump: u8,
}
```

The `Config` account also acts as the mint authority for the rewards token, which is a separate SPL token mint derived as a PDA from the config.

---

## Instructions

### `create_collection`

Creates a new Metaplex Core collection and initializes its staking configuration in the same instruction — the `Config` account and the rewards token mint are created alongside the collection, so configuration can never be front-run or set by anyone but the creator. The update authority is a PDA derived from the collection key, so the program is the sole authority over NFTs in the collection.

### `mint_nft`

Mints a new Core NFT into the collection. The update authority is the collection, ensuring the program can manage plugins.

### `stake`

Stakes an NFT from the collection.

- Verifies the user is the owner of the NFT and that the NFT belongs to the collection
- Adds (or updates) the Attribute Plugin with `staked = true` and `staked_at = <current timestamp>`
- Adds the FreezeDelegate Plugin if this is the first time staking; otherwise updates the existing one
- Adds the BurnDelegate Plugin if missing, delegating burns to the program
- Increments the collection's `total_staked` counter (adding the Attribute Plugin on first stake)

### `claim_rewards`

Mints accumulated rewards to the user's ATA **without** unstaking. There is no freeze lock on claiming — any full day staked pays out.

- Validates the NFT is currently staked
- Mints `full days since last claim * points_per_stake` reward tokens
- Resets the rewards clock (`staked_at = now`, `staked` stays `"true"`)
- Leaves the FreezeDelegate plugin untouched (asset stays frozen)
- Fails with `NoRewardsToClaim` if less than a full day has accrued

### `unstake`

Unstakes the NFT and mints rewards to the user.

- Validates the NFT is currently staked
- Checks that the minimum freeze period has elapsed
- Calculates the number of full days staked and mints `days * points_per_stake` reward tokens to the user's ATA
- Resets the staking attributes (`staked = false`, `staked_at = 0`)
- Thaws the asset (FreezeDelegate plugin stays on the asset with `false` state)
- Decrements the collection's `total_staked` counter

### `burn_staked_nft`

Permanently burns a staked NFT for a flat one-time bonus (`30 × points_per_stake`).

- Validates the NFT is currently staked
- Checks that the minimum freeze period has elapsed (same lock as unstake)
- Mints the bonus to the user's ATA (no per-day accrual on top)
- Thaws the asset, then burns it via the program's BurnDelegate (added at stake time)
- Decrements the collection's `total_staked` counter

---

## Architecture walkthrough

### Account constraints

The `Stake` and `Unstake` contexts both verify:

- The NFT's `owner` matches the signer
- The NFT's `update_authority` is the collection
- The collection's `update_authority` is the program's PDA

### PDA structure

| Account | Seeds |
| --- | --- |
| Update Authority | `["update_authority", collection]` |
| Config | `["config", collection]` |
| Rewards Mint | `["rewards", config]` |

---

## Running the tests

Tests run on LiteSVM against the freshly built `.so` — rebuild after any `src/` change.
Instructions are built through shared helpers in `programs/nft-staking-core/tests/common/mod.rs`,
straight from the program's Anchor types

```bash
# build the program
# Pinned to Anchor 0.32 / Solana 2.x by mpl-core
anchor build --tools-version v1.57 --arch v2
# run all LiteSVM tests
cargo test
```

## Tests

### create_collection

Create the collection: initializes the collection account, the `Config` PDA, and the rewards mint in one instruction.

Verifies:

- collection, config, and rewards mint accounts exist after creation.
- config holds the creator's `points_per_stake` and `freeze_period` values.

### mint_nft

Mint an NFT into the collection with the program as update authority.

Verifies:

- the NFT account exists after minting.

### stake

Stake an NFT: sets `staked = true`, timestamps it, freezes it, and delegates burns to the program.

Verifies:

- the NFT account still exists (the program never takes custody).
- Rejects staking an already-staked NFT (`AlreadyStaked`).

### unstake

Unstake an NFT: pays `days * points_per_stake` reward tokens and resets the staking attributes.

Verifies:

- 8 days staked pays exactly 80M reward tokens.
- unstake, re-stake, unstake pays a second full period (160M total) and returns the counter to zero.
- Rejects unstaking an NFT that was never staked (`NotStaked`).

### unstake_freeze

Enforce the minimum staking period before an exit.

Verifies:

- unstaking immediately after staking fails (`FreezePeriodNotElapsed`).
- exactly the 7-day freeze period already unlocks unstaking (70M paid).
- one day short of the freeze period still fails (`FreezePeriodNotElapsed`).

### claim

Claim rewards without unstaking: mints accrued tokens and resets the rewards clock, leaving the NFT staked and frozen.

Verifies:

- two claims with an 8-day gap pay 80M + 80M, then unstaking pays the third period (240M total).
- claiming with nothing accrued fails (`NoRewardsToClaim`).
- a single full day already pays out: claiming carries no freeze lock.
- Rejects claiming an NFT that was never staked (`NotStaked`).

### burn

Burn a staked NFT for a flat one-time bonus, destroying the asset.

Verifies:

- burning pays exactly `30 x points_per_stake` (300M) and guts the asset data.
- a burned NFT cannot be re-staked.
- Rejects burning before the freeze period elapses (`FreezePeriodNotElapsed`).
- Rejects burning an NFT that was never staked (`NotStaked`).

### collection_stats

Track the `total_staked` counter on the collection across NFTs and exits.

Verifies:

- staking two NFTs counts 1 → 2, unstaking them counts back to zero.
- unstaking one and burning the other counts 2 → 1 → 0.

### unauthorized

Strangers must not be able to touch someone else's NFT.

Verifies:

- Rejects staking, unstaking, claiming, and burning as a non-owner (`InvalidOwner`).

## Dependencies

```toml
anchor-lang = "0.32.3"
anchor-spl = "0.32.3"
mpl-core = { version = "0.11.1", features = ["anchor"] }
```
