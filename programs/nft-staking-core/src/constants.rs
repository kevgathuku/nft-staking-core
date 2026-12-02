//! PDA seeds shared by the program and its tests.

// PDA holding the collection's update authority.
pub const UPDATE_AUTHORITY_SEED: &[u8] = b"update_authority";
// PDA holding the staking config for a collection.
pub const CONFIG_SEED: &[u8] = b"config";
// PDA holding the rewards mint for a config.
pub const REWARDS_SEED: &[u8] = b"rewards";

// Attribute keys recording stake state on the NFT.
pub const STAKED_KEY: &str = "staked";
pub const STAKED_AT_KEY: &str = "staked_at";

// Serialized values of the STAKED_KEY attribute.
pub const STAKED: &str = "true";
pub const UNSTAKED: &str = "false";

// Counter tracking how many NFTs are currently staked in a collection.
pub const TOTAL_STAKED_KEY: &str = "total_staked";
