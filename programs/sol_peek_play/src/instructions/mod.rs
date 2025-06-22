//! Instruction handlers for the TSST Protocol
//!
//! This module contains all instruction processing logic for the program,
//! including deposit, claim, fund pot, initialization, and game logic.

pub mod claim_referral_instructions;
pub mod deposit_instructions;
pub mod fund_pot_instructions;
pub mod initialize_stakeholders_addresses_instructions;
pub mod initialize_instructions;
pub mod start_new_game_instructions;
pub mod winner_instructions;
pub mod claim_user_deposit_instructions;
pub mod withdraw_referral_allocation_instructions;
pub mod claim_stakeholder_instructions;

pub use claim_referral_instructions::*;
pub use deposit_instructions::*;
pub use fund_pot_instructions::*;
pub use initialize_stakeholders_addresses_instructions::*;
pub use initialize_instructions::*;
pub use start_new_game_instructions::*;
pub use winner_instructions::*;
pub use claim_user_deposit_instructions::*;
pub use withdraw_referral_allocation_instructions::*;
pub use claim_stakeholder_instructions::*;