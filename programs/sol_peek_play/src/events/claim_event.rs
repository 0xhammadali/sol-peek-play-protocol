use anchor_lang::prelude::*;

// Define an event to log successful claims for stakeholders
/// Event emitted when a stakeholder successfully claims their reward
#[event]
pub struct ClaimEvent {
    /// The public key of the claimer
    pub claimer: Pubkey,
    /// The amount claimed
    pub amount: u64,
}

// Define an event to log successful claims for referral
/// Event emitted when a referral claim is processed
#[event]
pub struct ReferralClaimEvent {
    /// The public key of the referral receiver
    pub receiver: Pubkey,
    /// The amount claimed via referral
    pub amount: u64,
    /// The associated deposit ID for the referral claim
    pub deposit_id: u32,
}
// USer deposit claim event
// Event emitted when a user claims a deposit
#[event]
pub struct UserDepositClaimEvent {
    pub claimer: Pubkey,
    pub amount: u64,
    pub deposit_id: u32,
}
