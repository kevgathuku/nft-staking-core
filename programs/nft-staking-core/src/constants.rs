//! PDA seeds shared by the program and its tests.

// PDA holding the collection's update authority.
pub const UPDATE_AUTHORITY_SEED: &[u8] = b"update_authority";
// PDA holding the staking config for a collection.
pub const CONFIG_SEED: &[u8] = b"config";
// PDA holding the rewards mint for a config.
pub const REWARDS_SEED: &[u8] = b"rewards";
