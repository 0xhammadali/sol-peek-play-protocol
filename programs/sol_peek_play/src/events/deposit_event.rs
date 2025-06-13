use anchor_lang::prelude::*;

/// Event emitted when a deposit is made to the protocol
#[event]
pub struct DepositEvent {
    /// Unique identifier for the deposit
    pub deposit_id: u32,
    /// Public key of the depositor
    pub depositor: Pubkey,
    /// Amount deposited
    pub amount: u64,
    /// Total amount in the pot after deposit
    pub pot_amount: u64,
    /// Amount allocated to referrals
    pub referral_amount: u64,
    /// Amount allocated to stakeholders
    pub stakeholders_amount: u64,
    /// Timestamp of the deposit event
    pub timestamp: i64,
}
