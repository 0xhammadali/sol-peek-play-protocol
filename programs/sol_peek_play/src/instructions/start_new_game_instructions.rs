use crate::{ utils::transfer_lamports, CustomErrors, StartNewGame,Decimal };
use anchor_lang::prelude::*;
use chainlink_solana as chainlink;

pub fn process_start_new_game(ctx: Context<StartNewGame>, timer: i64) -> Result<()> {
    let master = &mut ctx.accounts.master;
    let addresses = &mut ctx.accounts.addresses;
    let signer = &mut ctx.accounts.authority;
    let game_state = &mut ctx.accounts.game_state;
    //FIXME: Add Oracle price feed logic , to trigger only if price is high enough

    let feed_account_info = ctx.accounts.feed_account.clone();
    let chainlink_program_info = ctx.accounts.chainlink_program.clone();

    let round = chainlink::latest_round_data(
        chainlink_program_info.clone(),
        feed_account_info.clone()
    )?;
    msg!("Latest price: {}", round.answer);

    let decimals = chainlink::decimals(chainlink_program_info, feed_account_info)?;
    msg!("Decimals: {}", decimals);

    let price = round.answer;
    let current_price = Decimal::new(price, decimals.into());
    msg!("Chainlink price (decimal): {}", current_price.to_i128());
    msg!("game_state.last_sol_high  {}", game_state.last_sol_high);

    // Safety checks
    require!(current_price.to_i128() > 0, CustomErrors::InvalidPriceFeed);
    // Only allow new game if price exceeds last known high
    require!(
        current_price.to_i128() > game_state.last_sol_high,
        CustomErrors::PriceNotHighEnough
    );


    // Update the high price
    game_state.last_sol_high = current_price.to_i128();

    // Proceed with starting game logic
    game_state.game_timer = timer; // Example field
    game_state.game_round += 1;
    // Check ownership
    if master.owner != signer.key() {
        msg!("Authority check failed: owner is not the signer.");
        return err!(CustomErrors::Unauthorized);
    }
    // Check ownership
    if !master.winner_announced {
        msg!("this function only callable after winner announced.");
        return err!(CustomErrors::GameNotEnded);
    }


    let mut pending_amount = 0;
    // Reset claimable values for stakeholders
    for addr in addresses.addr1.iter_mut() {
        if addr.claimable > 0 {
            msg!(
                "Resetting unclaimed tokens for stakeholder {}: {} lamports",
                addr.address,
                addr.claimable
            );
            pending_amount += addr.claimable;
            addr.claimable = 0; // Clear claimable amounts
        }
    }

    pending_amount += master.referral_amount;

    // Include any unallocated referral contributions
    master.total_referral_deposited = 0;

    transfer_lamports(
        &mut master.to_account_info(),
        &mut ctx.accounts.addr2.to_account_info(),
        pending_amount
    )?;
    let clock = Clock::get()?;
    // Reset the game state
    master.end_sec = 86400; // Reset end time to 24 hours
    master.start_sec = timer; // Reset start interval
    //FIXME: Set game started to true
    master.game_started = true; // Set game as started
    master.start_time = clock.unix_timestamp; // Set start time to now
    master.last_deposit_id = 0; // Reset deposit ID
    master.deposit_amount = 10_000_000; // Reset deposit amount
    master.total_deposited = 0; // Reset total deposits
    master.pot_amount = 0; // Reset pot amount
    master.referral_amount = 0; // Reset referral amount
    master.total_referral_deposited = 0; // Reset aggregated referral contributions
    master.addr_one_amount = 0; // Reset address one amount
    master.winner_announced = false; // Reset winner status
    master.gas_fee = 5000; // Default gas fee
    master.last_depositor = Pubkey::default(); // Clear the last depositor

    msg!("New game started successfully by the owner");

    Ok(())
}
