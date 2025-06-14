use anchor_lang::{
    prelude::*,
    solana_program::{ clock::Clock, program::invoke, system_instruction::transfer },
};

use crate::{
    events::DepositEvent,
    utils::calculate_percentage,
    CustomErrors,
    Depositor,
    UserData,
};
///@Notice: Allow users to deposit regardless of whether the game started or not.
///@dev: But donot set the start time unless game_started is true.
pub fn process_deposit(ctx: Context<Depositor>, amount: u64) -> Result<()> {
    let master = &mut ctx.accounts.master;
    let addresses = &mut ctx.accounts.addresses;

    let addr2 = &mut ctx.accounts.addr2;
    let addr3 = &mut ctx.accounts.addr3;
    let addr4 = &mut ctx.accounts.addr4;

    if
        addresses.addr2 != addr2.key() ||
        addresses.addr3 != addr3.key() ||
        addresses.addr4 != addr4.key()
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
    let referral_share_total = calculate_percentage(amount, 48);

    let user = &mut ctx.accounts.user;
    // Track actual referral payout

    // ===================== Referral Logic =======================
    // Case 1: User A deposits — no referral
    // Case 2: User B referred by A — full 48% to A
    // Case 3: User C referred by B (who was referred by A) — (2*A + B)/2
    // Set referrer if not already set, and referred_by account is passed
    if user.referrer.is_none() {
        if let Some(ref_by) = &ctx.accounts.referred_by {
            user.referrer = Some(ref_by.key());
            msg!("Setting user.referrer to {}", ref_by.key());
            //Check: Ensure user is not referring themselves
            if user.key() == ref_by.key() {
                return Err(CustomErrors::InvalidReferrer.into());
            }
        }
    }
    if let Some(referred_by_account) = &mut ctx.accounts.referred_by {
        if referred_by_account.referrer.is_none() {
            if let Some(grand_ref_acc) = &ctx.accounts.referred_by_referrer {
                referred_by_account.referrer = Some(grand_ref_acc.key());
                msg!("Setting referred_by_account.referrer to {}", grand_ref_acc.key());
                 //Check: Ensure user is not referring themselves
                if user.key() == grand_ref_acc.key() {
                    return Err(CustomErrors::InvalidReferrer.into());
                }
            }
        }
    }
    let mut referral_payout = 0u64;
    if let Some(referred_by) = user.referrer {
        if let Some(referred_by_account) = &ctx.accounts.referred_by {
            if referred_by_account.key() == referred_by {
                let mut a_share = 0u64;
                let mut b_share = 0u64;

                if let Some(grand_referrer) = referred_by_account.referrer {
                    if let Some(grand_referrer_account) = &ctx.accounts.referred_by_referrer {
                        if grand_referrer_account.key() == grand_referrer {
                            // Get weighted deposits
                            let a_weight = grand_referrer_account.total_deposited
                                .checked_mul(2)
                                .unwrap_or(0);
                            let b_weight = referred_by_account.total_deposited;
                            let total_weight = a_weight + b_weight;
                            msg!(
                                "Grand referrer weight: {}, Referrer weight: {}, Total weight: {}",
                                a_weight,
                                b_weight,
                                total_weight
                            );

                            if total_weight > 0 {
                                a_share =
                                    referral_share_total.checked_mul(a_weight).unwrap_or(0) /
                                    total_weight;
                                b_share = referral_share_total - a_share;
                            } else {
                                // fallback: 100% to B
                                b_share = referral_share_total;
                            }

                            // Payout to A (grand referrer)
                            if a_share > 0 {
                                invoke(
                                    &transfer(&buyer.key(), &grand_referrer_account.key(), a_share),
                                    &[
                                        buyer.to_account_info(),
                                        grand_referrer_account.to_account_info(),
                                        ctx.accounts.system_program.to_account_info(),
                                    ]
                                )?;
                                msg!("Payout to grand referrer: {} lamports", a_share);
                            }

                            // Payout to B (referrer)
                            if b_share > 0 {
                                invoke(
                                    &transfer(&buyer.key(), &referred_by_account.key(), b_share),
                                    &[
                                        buyer.to_account_info(),
                                        referred_by_account.to_account_info(),
                                        ctx.accounts.system_program.to_account_info(),
                                    ]
                                )?;
                                msg!("Payout to referrer: {} lamports", b_share);
                            }

                            referral_payout = a_share + b_share;
                            msg!("a_share: {}, b_share: {}", a_share, b_share);
                        }
                    }
                } else {
                    // Only B is present → full 48% to B
                    invoke(
                        &transfer(&buyer.key(), &referred_by_account.key(), referral_share_total),
                        &[
                            buyer.to_account_info(),
                            referred_by_account.to_account_info(),
                            ctx.accounts.system_program.to_account_info(),
                        ]
                    )?;
                    referral_payout = referral_share_total;
                    msg!("Payout to referrer (no grand referrer): {} lamports", referral_share_total);
                }
            }
        }
    } else {
        // No referrer at all → full 48% goes to master
        invoke(
            &transfer(&buyer.key(), &master.key(), referral_share_total),
            &[
                buyer.to_account_info(),
                master.to_account_info(),
                ctx.accounts.system_program.to_account_info(),
            ]
        )?;
        referral_payout = referral_share_total;
        msg!("No referrer found, full referral share to master: {} lamports", referral_share_total);
    }

    // Transfer remaining amounts to master (excluding referral payout)
    let master_remaining_share = pot_amount + stakeholders_amount;

    msg!(
        " Master Allocation -> pot_amount + referrals_wallet_amount + stakeholders_amount {}",
        pot_amount + referral_share_total + stakeholders_amount
    );
    invoke(
        &transfer(&buyer.key(), &master.key(), master_remaining_share),
        &[
            buyer.to_account_info(),
            master.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ]
    )?;

    master.pot_amount += pot_amount;
    master.referral_amount += referral_share_total;
    master.addr_one_amount += stakeholders_amount;

    invoke(
        &transfer(&buyer.key(), &addr2.key(), wallet_1_amount),
        &[
            buyer.to_account_info(),
            addr2.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ]
    )?;
    invoke(
        &transfer(&buyer.key(), &addr3.key(), wallet_2_amount),
        &[
            buyer.to_account_info(),
            addr3.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ]
    )?;
    invoke(
        &transfer(&buyer.key(), &addr4.key(), wallet_3_amount),
        &[
            buyer.to_account_info(),
            addr4.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ]
    )?;

    // @dev The 9% stakeholders_amount is further split across entries in addresses.addr1, based on their percentage share.
    for address_data in addresses.addr1.iter_mut() {
        let address_share = calculate_percentage(stakeholders_amount, address_data.per as u64);
        //maintain the share of each address for future claims
        address_data.claimable += address_share;
    }

    // UPdate master
    master.deposit_amount += 1000;
    master.total_deposited += amount;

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
    user.user_last_deposit_id += 1;
    let user_deposit_id = user.user_last_deposit_id;
    msg!("user deposit id: {}", user.user_last_deposit_id);
    user.total_deposited += amount;
    user.user_address = buyer.key();
    user.user_deposits.push(UserData {
        deposit_id: user_deposit_id, //FIXME: Add each user deposit id only
        amount_deposited: amount,
        claimed: 0,
    });

    // Emit deposit event
    emit!(DepositEvent {
        deposit_id,
        depositor: buyer.key(),
        amount,
        pot_amount,
        referral_amount: referral_share_total,
        stakeholders_amount,
        timestamp: clock.unix_timestamp,
    });

    msg!("Deposit id: {}", master.last_deposit_id);
    msg!("Depositor: {}", buyer.key());

    Ok(())
}
