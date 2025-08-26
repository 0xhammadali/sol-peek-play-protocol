use anchor_lang::prelude::*;
use std::str::FromStr;
use crate::{CustomErrors, Initialize, Master };

pub fn process_initialize(ctx: Context<Initialize>, sol_all_time_high_price: i128) -> Result<()> {
    let addresses = &mut ctx.accounts.addresses;
    let game_state = &mut ctx.accounts.game_state;

    game_state.last_sol_high = sol_all_time_high_price; // Set the initial high price
    game_state.game_timer = 0; // Initial game timer
    game_state.game_round = 0; // Initial game round
    msg!("Game state initialized with last SOL high price: {}", game_state.last_sol_high);
    // Explicitly set the addresses
    addresses.addr2 = Pubkey::from_str("C76nZKcWDusY41ziu9Vf1btmFH248MwmKFEZWWmC8dk1").map_err(|_| {
        msg!("Failed to parse pubkey for addr2");
        CustomErrors::InvalidAddress
    })?;
    addresses.addr3 = Pubkey::from_str("HbqGo7r8ejj8WXQxBuDVt3DSpnxVJhF6g84hGc9gtFLe").map_err(|_| {
        msg!("Failed to parse pubkey for addr3");
        CustomErrors::InvalidAddress
    })?;
    addresses.addr4 = Pubkey::from_str("K5TZW53FKKpjYq2zmTBg6DYXZKpXPvYpfjVQ12HUwrw").map_err(|_| {
        msg!("Failed to parse pubkey for addr4");
        CustomErrors::InvalidAddress
    })?;

    // Use `set_inner` to initialize the `Master` structure
    let master_inner = Master {
        end_sec: 86400, // End time interval: 24 hours
        start_sec: 600, // Start time interval: 2 minutes
        start_time: Clock::get()?.unix_timestamp, // Game start time (not yet started)
        last_deposit_id: 0, // Initial deposit ID
        deposit_amount: 10_000_000, // Initial deposit requirement
        total_deposited: 0, // Total deposits start at 0
        referral_amount: 0, // Initial referral pool amount
        total_referral_deposited: 0,
        pot_amount: 0, // Initial pot amount
        addr_one_amount: 0, // Initial amount for addr1 pool
        owner: ctx.accounts.signer.key(), // Set owner to the signer of the transaction
        last_depositor: Pubkey::default(), // No depositor at initialization
        winner_announced: false, // Winner not announced at start
        game_started: true, // FIXME: Game not started yet
        gas_fee: 5000, // Initial gas fee
        total_percentage_distributed: 0.0, // Total distributed percentage
        //Setting the top 3 depositer logic  only if the game started
        current_day: 0, // No day tracking yet
        day_total_deposit: 0, // No deposits yet
        top_depositors: [Pubkey::default(); 3], // Empty leaderboard
        top_depositor_amounts: [0; 3],
        top_depositor_counts: [0; 3], // Counts initialized to 0
    };

    // Safely set the master account's inner data
    ctx.accounts.master.set_inner(master_inner);

    msg!("Master and addresses initialized successfully!");

    Ok(())
}
