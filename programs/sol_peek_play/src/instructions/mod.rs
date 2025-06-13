//! Instruction handlers for the TSST Protocol
//!
//! This module contains all instruction processing logic for the program,
//! including deposit, claim, fund pot, initialization, and game logic.

pub mod claim_address_one_instructions;
pub mod claim_referral_instructions;
pub mod deposit_instructions;
pub mod fund_pot_instructions;
pub mod initialize_addresses_instructions;
pub mod initialize_instructions;
pub mod start_new_game;
pub mod winner_instructions;
pub mod claim_user_deposit;

pub use claim_address_one_instructions::*;
pub use claim_referral_instructions::*;
pub use deposit_instructions::*;
pub use fund_pot_instructions::*;
pub use initialize_addresses_instructions::*;
pub use initialize_instructions::*;
pub use start_new_game::*;
pub use winner_instructions::*;
pub use claim_user_deposit::*;