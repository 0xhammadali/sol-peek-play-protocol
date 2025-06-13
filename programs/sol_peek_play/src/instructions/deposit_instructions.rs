use anchor_lang::{
    prelude::*,
    solana_program::{clock::Clock, program::invoke, system_instruction::transfer},
};

use crate::{events::DepositEvent, utils::calculate_percentage, CustomErrors, Depositor, UserData};
///@Notice: Allow users to deposit regardless of whether the game started or not.
///@dev: But donot set the start time unless game_started is true.
pub fn process_deposit(ctx: Context<Depositor>, amount: u64) -> Result<()> {
    
    let master = &mut ctx.accounts.master;
    let addresses = &mut ctx.accounts.addresses;

    let addr2 = &mut ctx.accounts.addr2;
    let addr3 = &mut ctx.accounts.addr3;
    let addr4 = &mut ctx.accounts.addr4;
    let user = &mut ctx.accounts.user;

    if addresses.addr2 != addr2.key()
        || addresses.addr3 != addr3.key()
        || addresses.addr4 != addr4.key()
    {
        return err!(CustomErrors::EnterCorrectAddresses);
    }

    let buyer = &mut ctx.accounts.buyer;
    let clock = Clock::get()?;
    //allow depositor to deposit even if game has not started.
    if master.game_started && master.start_time == 0 {
        master.start_time = clock.unix_timestamp;
    }

    
    if master.deposit_amount > amount {
        return err!(CustomErrors::DepositCorrectAmount);
    }
    // let time_elapsed = clock.unix_timestamp - master.start_time;
    // if time_elapsed > master.start_sec {
    //     return err!(CustomErrors::CounterEnded);
    // }


    // @notice  if user deposits 1000 lamports 
    //  pot amount = 20% of 1000 = 200 lamports
    //  wallet_1_amount = 5% of 1000 = 50 lamports
    //  wallet_2_amount = 9% of 1000 = 90 lamports
    //  wallet_3_amount = 9% of 1000 = 90 lamports
    //  stakeholders_amount = 9% of 1000 = 90 lamports
    //  referrals_wallet_amount = 48% of 1000 = 480 lamports
    //  total = 200 + 50 + 90 + 90 + 90 + 480 = 1000 lamports
    // Calculate amounts
    let pot_amount = calculate_percentage(amount, 20);

    let wallet_1_amount = calculate_percentage(amount, 5);
    let wallet_2_amount = calculate_percentage(amount, 9);
    let wallet_3_amount = calculate_percentage(amount, 9);
    let stakeholders_amount = calculate_percentage(amount, 9);
    let referrals_wallet_amount = calculate_percentage(amount, 48);
    msg!(" Master Allocation -> pot_amount + referrals_wallet_amount + stakeholders_amount {}",pot_amount + referrals_wallet_amount + stakeholders_amount);
    invoke(
        &transfer(
            &buyer.key(),
            &master.key(),
            pot_amount + referrals_wallet_amount + stakeholders_amount,
        ),
        &[
            buyer.to_account_info(),
            master.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
    )?;

    master.pot_amount += pot_amount;
    master.referral_amount += referrals_wallet_amount;
    master.addr_one_amount += stakeholders_amount;

    invoke(
        &transfer(&buyer.key(), &addr2.key(), wallet_1_amount),
        &[
            buyer.to_account_info(),
            addr2.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
    )?;
    invoke(
        &transfer(&buyer.key(), &addr3.key(), wallet_2_amount),
        &[
            buyer.to_account_info(),
            addr3.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
    )?;
    invoke(
        &transfer(&buyer.key(), &addr4.key(), wallet_3_amount),
        &[
            buyer.to_account_info(),
            addr4.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
    )?;
 
   // @dev The 9% stakeholders_amount is further split across entries in addresses.addr1, based on their percentage share.
    for address_data in addresses.addr1.iter_mut() {
        let address_share = calculate_percentage(stakeholders_amount, (address_data.per) as u64);
        //maintain the share of each address for future claims
        address_data.claimable += address_share
    }

    // UPdate master
    master.deposit_amount += 1000;
    master.total_deposited += amount;

    // let end_time = master.start_time + master.start_sec;
    // let time_to_end = end_time.checked_sub(clock.unix_timestamp).unwrap_or(0);
    // let increment = master.end_sec.checked_sub(time_to_end).unwrap_or(0).min(30);

    // if time_to_end < master.end_sec {
    //     master.start_sec += increment;
    // }
    //FIXME: Rounded this logic if the game started, the timer logic wont run
    if master.game_started {
    let time_elapsed = clock.unix_timestamp - master.start_time;

    if time_elapsed > master.start_sec {
        return err!(CustomErrors::CounterEnded);
    }

    let end_time = master.start_time + master.start_sec;
    let time_to_end = end_time.checked_sub(clock.unix_timestamp).unwrap_or(0);
    let increment = master.end_sec.checked_sub(time_to_end).unwrap_or(0).min(30);

    if time_to_end < master.end_sec {
        master.start_sec += increment;
    }
}

    master.last_deposit_id += 1;
    master.last_depositor = buyer.key();
    let deposit_id = master.last_deposit_id;
    msg!("master.last_deposit_id or depositid: {}", master.last_deposit_id);
    user.user_address = buyer.key();
    user.user_deposits.push(UserData {
        deposit_id,
        amount_deposited: amount,
        claimed: 0,
    });

    // Emit deposit event
    emit!(DepositEvent {
        deposit_id,
        depositor: buyer.key(),
        amount,
        pot_amount,
        referral_amount: referrals_wallet_amount,
        stakeholders_amount,
        timestamp: clock.unix_timestamp,
    });

    msg!("Deposit id: {}", master.last_deposit_id);
    msg!("Depositor: {}", buyer.key());

    Ok(())
}
