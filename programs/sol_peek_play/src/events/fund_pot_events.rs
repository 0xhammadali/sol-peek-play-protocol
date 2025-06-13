use anchor_lang::prelude::*;

/// Event emitted when the pot is funded
#[event]
pub struct FundPotEvent {
    /// Public key of the funder
    pub from: Pubkey,
    /// Public key of the pot account
    pub to: Pubkey,
    /// Amount added to the pot
    pub amount: u64,
    /// Total amount in the pot after funding
    pub pot_amount: u64,
}
