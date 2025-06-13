use anchor_lang::{prelude::*, solana_program::clock::Clock};

use crate::{
    errors::CustomErrors, events::winner_event::WinnerEvent, utils::transfer_lamports, Winner,
};
// Winner Function
pub fn process_winner(ctx: Context<Winner>) -> Result<()> {
    let master = &mut ctx.accounts.master;
    let signer = &ctx.accounts.signer;

    // Check ownership
    if master.owner != signer.key() {
        msg!("Authority check failed: owner is not the signer.");
        return err!(CustomErrors::Unauthorized);
    }

    // Check if called before first deposit
    if master.last_depositor == Pubkey::default() {
        msg!("Game not started yet.");
        return err!(CustomErrors::CallBeforeFirstDeposit);
    }

    if master.winner_announced {
        return err!(CustomErrors::WinnerAnnouncedError);
    }

    if ctx.accounts.last_depositor.key() != master.last_depositor {
        return err!(CustomErrors::AddressNotParticipated);
    }

    if master.start_sec == 0 {
        return err!(CustomErrors::CounterNotEnded);
    }

    let clock = Clock::get()?;
    let time_elapsed = clock.unix_timestamp - master.start_time;

    if time_elapsed < master.start_sec {
        return err!(CustomErrors::CounterNotEnded);
    }

    let winner_reward_amount = master.pot_amount;

    transfer_lamports(
        &mut master.to_account_info(),
        &mut ctx.accounts.last_depositor.to_account_info(),
        winner_reward_amount,
    )?;

    master.winner_announced = true;
    msg!("Winner Claimed Successfully: {}", winner_reward_amount);
    msg!("Winner: {}", master.last_depositor.key());

    // Emit the winner event
    emit!(WinnerEvent {
        winner: master.last_depositor.key(),
        reward_amount: winner_reward_amount,
        timestamp: clock.unix_timestamp,
    });

    Ok(())
}
