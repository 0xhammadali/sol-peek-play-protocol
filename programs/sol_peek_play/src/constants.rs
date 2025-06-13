//! Constants used throughout the TSST Protocol
//! 
//! These constants define the seeds used for PDA (Program Derived Address) generation
//! and other protocol-wide constants.

/// Seed used for generating the master account PDA
pub const MASTER_SEED: &str = "master001";

/// Seed used for generating the stakeholder addresses PDA
pub const ADDRESSES_SEED: &str = "address001";

/// Seed used for generating user token account PDAs
pub const USER_SEED: &str = "user_seed";

/// Seed used for generating the global state PDA
pub const GAME_STATE_SEED: &str = "game001";
