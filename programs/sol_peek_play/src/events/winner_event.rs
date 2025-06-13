use anchor_lang::prelude::*;

/// Event emitted when a winner is selected in the protocol
#[event]
pub struct WinnerEvent {
    /// Public key of the winner
    pub winner: Pubkey,
    /// Amount of reward given to the winner
    pub reward_amount: u64,
    /// Timestamp of the winner selection
    pub timestamp: i64,
}
