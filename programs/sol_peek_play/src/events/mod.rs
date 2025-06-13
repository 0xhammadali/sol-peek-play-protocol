//! Event definitions for the TSST Protocol
//! 
//! This module contains all event structures that are emitted by the program
//! to track important state changes and user actions.

pub mod claim_event;
pub mod deposit_event;
pub mod fund_pot_events;
pub mod winner_event;

pub use claim_event::*;
pub use deposit_event::*;
pub use fund_pot_events::*;
pub use winner_event::*;
