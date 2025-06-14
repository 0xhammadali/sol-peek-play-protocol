//! TSST Protocol - A Solana-based smart contract for managing deposits and rewards
//! 
//! This program implements a deposit and reward system with the following features:
//! - Initialization of the contract and stakeholder addresses
//! - Deposit management
//! - Reward distribution
//! - Game mechanics with winner selection
//! - Referral system

use anchor_lang::prelude::*;
// use borsh::{BorshDeserialize, BorshSerialize};

mod constants;
pub mod errors;
pub mod instructions;
mod program_accounts;
pub mod state;

use program_accounts::*;

use {constants::*, errors::*, instructions::*, state::*};

pub mod events;
mod utils;

/// Program ID for the TSST Protocol
declare_id!("7jSE1BaHsX2x1bJqcER6wyasfx77P8xsGC3FbX1HU3LA");

#[program]
mod sol_peek_play {

    use super::*;

    /// Initializes the contract with default settings
    /// 
    /// # Arguments
    /// * `ctx` - Context containing the accounts needed for initialization
    pub fn initialize(ctx: Context<Initialize>, sol_all_time_high_price: i128) -> Result<()> {
        process_initialize(ctx,sol_all_time_high_price)
    }

    /// Initializes up to 10 stakeholder addresses with their respective percentages
    /// 
    /// # Arguments
    /// * `ctx` - Context containing the accounts needed for initialization
    /// * `custom_addresses` - Vector of public keys for stakeholder addresses
    /// * `custom_per` - Vector of percentage allocations for each stakeholder
    pub fn initialize_addresses(
        ctx: Context<InitializeAddresses>,
        custom_addresses: Vec<Pubkey>,
        custom_per: Vec<f32>,
    ) -> Result<()> {
        process_initialize_addresses(ctx, custom_addresses, custom_per)
    }

    /// Funds the reward pot with the specified amount
    /// 
    /// # Arguments
    /// * `ctx` - Context containing the accounts needed for funding
    /// * `pot_amount` - Amount to be added to the reward pot
    pub fn fund_pot(ctx: Context<InitializeAddresses>, pot_amount: u64) -> Result<()> {
        process_fund_pot(ctx, pot_amount)
    }

    /// Processes a deposit from a user
    /// 
    /// # Arguments
    /// * `ctx` - Context containing the accounts needed for deposit
    /// * `amount` - Amount to be deposited
    pub fn deposit(ctx: Context<Depositor>, amount: u64) -> Result<()> {
        process_deposit(ctx, amount)
    }

    /// Allows a stakeholder to claim their rewards
    /// 
    /// # Arguments
    /// * `ctx` - Context containing the accounts needed for claiming
    pub fn claim_address_one(ctx: Context<InitializeAddresses>) -> Result<()> {
        process_claim_address_one(ctx)
    }

    /// Processes a referral claim with the specified amount and deposit ID
    /// 
    /// # Arguments
    /// * `ctx` - Context containing the accounts needed for referral claim
    /// * `amount` - Amount to be claimed
    /// * `deposit_id` - ID of the associated deposit
    pub fn claim_referral(ctx: Context<ClaimReferral>, amount: u64, deposit_id: u32) -> Result<()> {
        process_claim_referral(ctx, amount, deposit_id)
    }

    /// user Claim sol in terms of  deposit
    pub fn claim_user_deposit(ctx: Context<ClaimUserDeposit>, deposit_id: u32) -> Result<()> {
        process_claim_user_deposit(ctx, deposit_id)
    }
    /// Allows a user to claim their rewards based on the deposit ID
    /// Selects and processes the winner of the current game round
    /// 
    /// # Arguments
    /// * `ctx` - Context containing the accounts needed for winner selection
    pub fn winner(ctx: Context<Winner>) -> Result<()> {
        process_winner(ctx)
    }

    /// Starts a new game round with the specified timer
    /// 
    /// # Arguments
    /// * `ctx` - Context containing the accounts needed for starting a new game
    /// * `timer` - Duration of the new game round in seconds
    pub fn start_new_game(ctx: Context<StartNewGame>, timer: i64) -> Result<()> {
        process_start_new_game(ctx, timer)
    }

    pub fn withdraw_referral_allocation(
        ctx: Context<WithdrawReferralAllocation>,
    ) -> Result<()> {
        process_withdraw_referral_allocation(ctx)
    }
}

/// A simple decimal struct for handling fixed-point arithmetic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decimal {
    pub value: i128,
    pub decimals: u32,
}

impl Decimal {
    pub fn new(value: i128, decimals: u32) -> Self {
        Decimal { value, decimals }
    }

    pub fn to_u64(&self) -> u64 {
        if self.decimals == 0 {
            return self.value as u64;
        }
        if self.value < 0 {
            0
        } else {
            (self.value / (10_i128).pow(self.decimals)) as u64
        }
    }
     pub fn to_i128(&self) -> i128 {
        self.value
    }
}

impl std::fmt::Display for Decimal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut scaled_val = self.value.to_string();
        if scaled_val.len() <= (self.decimals as usize) {
            scaled_val.insert_str(
                0,
                &vec!["0"; self.decimals as usize - scaled_val.len()].join(""),
            );
            scaled_val.insert_str(0, "0.");
        } else {
            scaled_val.insert(scaled_val.len() - (self.decimals as usize), '.');
        }
        f.write_str(&scaled_val)
    }
}
