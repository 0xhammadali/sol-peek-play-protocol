use anchor_lang::{
    prelude::*,
    solana_program::{ clock::Clock, program::invoke, system_instruction::transfer },
};

use crate::{ events::DepositEvent, utils::calculate_percentage, CustomErrors, Depositor, UserData };
///@Notice: Allow users to deposit regardless of whether the game started or not.
///@dev: But donot set the start time unless game_started is true.
///@Notice: Allow Stakeholders to deposit and increase their deposit count to 30+ and receive daily 2% in claim_stakeholder_instruction.rs.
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
    // Obtain current timestamp once for the entire handler
    let clock = Clock::get()?;
    // `clock` already obtained earlier for day tracking; reuse it below.

    if master.game_started && master.start_time == 0 {
        master.start_time = clock.unix_timestamp;
    }

    if master.deposit_amount > amount {
        return err!(CustomErrors::DepositCorrectAmount);
    }
    // @notice  if user_pda deposits 1000 lamports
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

    // Mutable reference to the current user_pda account
    let user_pda = &mut ctx.accounts.user_pda;

    // Track actual referral payout

    // ===================== Referral Logic =======================
    // Case 1: User A deposits — no referral
    // Case 2: User B referred by A — full 48% to A
    // Case 3: User C referred by B (who was referred by A) — (2*A + B)/2
    // Set referrer if not already set, and referred_by account is passed
    if user_pda.referrer.is_none() {
        if let Some(ref_by) = &ctx.accounts.referred_by {
            user_pda.referrer = Some(ref_by.key());
            msg!("Setting user_pda.referrer to {}", ref_by.key());
            //Check: Ensure user_pda is not referring themselves
            if user_pda.key() == ref_by.key() {
                return Err(CustomErrors::InvalidReferrer.into());
            }
        }
    }
    if let Some(referred_by_account) = &mut ctx.accounts.referred_by {
        if referred_by_account.referrer.is_none() {
            if let Some(grand_ref_acc) = &ctx.accounts.referred_by_referrer {
                referred_by_account.referrer = Some(grand_ref_acc.key());
                msg!("Setting referred_by_account.referrer to {}", grand_ref_acc.key());
                //Check: Ensure user_pda is not referring themselves
                if user_pda.key() == grand_ref_acc.key() {
                    return Err(CustomErrors::InvalidReferrer.into());
                }
            }
        }
    }
    if let Some(referred_by) = user_pda.referrer {
        if let Some(referred_by_account) = &ctx.accounts.referred_by {
            if referred_by_account.key() == referred_by {
                let mut a_share = 0u64;
                let mut b_share = 0u64;

                if let Some(grand_referrer) = referred_by_account.referrer {
                    if let Some(grand_referrer_account) = &ctx.accounts.referred_by_referrer {
                        if grand_referrer_account.key() == grand_referrer {
                            let a_weight = grand_referrer_account.total_deposited;
                            let b_weight = referred_by_account.total_deposited;
                            let total_weight = a_weight + b_weight;

                            if total_weight > 0 {
                                a_share = referral_share_total
                                    .checked_mul(a_weight)
                                    .unwrap_or(0)
                                    .checked_div(total_weight)
                                    .unwrap_or(0);
                                b_share = referral_share_total.saturating_sub(a_share);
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

    // --------------------- Daily Leaderboard & Milestone Logic ---------------------
    // Determine the current day (UTC) by dividing unix_timestamp by 86400 (seconds per day)
    let current_day: i64 = clock.unix_timestamp / 3_600; //FIXME:changing it to 1 day logic for testing

    // If this is the first ever deposit (current_day == 0) set the day tracking
    if master.current_day == 0 {
        master.current_day = current_day;
    }

    // If the day has changed, distribute the 3% daily reward to top depositors of the PREVIOUS day
    if current_day != master.current_day {
        msg!("When x user_pda deposits after a day change so 3% will automatically distributed");
        // Calculate 3% of the total deposit of the previous day
        let reward_total = calculate_percentage(master.day_total_deposit, 3);
        if reward_total > 0 {
            // Signer seeds for master PDA

            // Helper array of optional account references
            let top_accs: [Option<&UncheckedAccount>; 3] = [
                ctx.accounts.top_depositor_0.as_ref(),
                ctx.accounts.top_depositor_1.as_ref(),
                ctx.accounts.top_depositor_2.as_ref(),
            ];

            // Collect provided accounts (non-null) into a vector
            let provided_accs: Vec<&UncheckedAccount> = top_accs.iter().flatten().cloned().collect();

            if !provided_accs.is_empty() {
                let share_each = reward_total / provided_accs.len() as u64;

                for acc in provided_accs {
                    msg!("Distributing daily reward to account {}", acc.key());
                    **master.to_account_info().try_borrow_mut_lamports()? -= share_each;
                    **acc.to_account_info().try_borrow_mut_lamports()? += share_each;
                
                }
            } else {
                msg!("No top depositor accounts supplied – skipping daily reward distribution");
            }

            // Track distributed percentage (optional aggregation)
            master.total_percentage_distributed += 3.0;

            //Milestone-2 2.c Stakeholder Bonus (2% of daily deposit) 
            let stakeholders_bonus_total = calculate_percentage(master.day_total_deposit, 2);
            if stakeholders_bonus_total > 0 {
                // Determine eligible stakeholders ( > 30 lifetime deposits )
                let eligible_indices: Vec<usize> = addresses
                    .addr1
                    .iter()
                    .enumerate()
                    .filter(|(_, a)| a.deposit_count > 30)
                    .map(|(i, _)| i)
                    .collect();

                if !eligible_indices.is_empty() {
                    let share_each = stakeholders_bonus_total / eligible_indices.len() as u64;

                    for idx in eligible_indices {
                        addresses.addr1[idx].claimable = addresses.addr1[idx]
                            .claimable
                            .saturating_add(share_each);
                    }

                    // Add the bonus into master.addr_one_amount so the funds are accounted for
                    master.addr_one_amount = master.addr_one_amount.saturating_add(stakeholders_bonus_total);
                    msg!(
                        "Distributed stakeholders daily bonus of {} lamports across",
                        stakeholders_bonus_total,
                    );
                }
            }
        }

        // Reset leaderboard & daily counters for the new day
        master.current_day = current_day;
        master.day_total_deposit = 0;
        master.top_depositors = [Pubkey::default(); 3];
        master.top_depositor_counts = [0; 3];
        msg!("Leaderboard reset for new day {}", current_day);
        msg!(
            "top_depositors: [{}, {}, {}] counts: [{}, {}, {}]",
            master.top_depositors[0],
            master.top_depositors[1],
            master.top_depositors[2],
            master.top_depositor_counts[0],
            master.top_depositor_counts[1],
            master.top_depositor_counts[2]
        );
    }

    // Update daily counters with this incoming deposit (after possible reset)
    master.day_total_deposit = master.day_total_deposit.saturating_add(amount);
    msg!("After deposit, day_total_deposit: {}", master.day_total_deposit);

    master.last_deposit_id += 1;
    master.last_depositor = buyer.key();
    let deposit_id = master.last_deposit_id;
    msg!("master.last_deposit_id or depositid: {}", master.last_deposit_id);

    // ------------------ Update user_pda's daily deposit count & leaderboard ------------------
    let depositor_pk = buyer.key();
    // Reset user_pda's counter if day changed
    if user_pda.last_deposit_day != master.current_day {
        user_pda.daily_deposit_count = 0;
        user_pda.last_deposit_day = master.current_day;
    }
    user_pda.daily_deposit_count = user_pda.daily_deposit_count.saturating_add(1);

    // Update leaderboard stored in master
    // Check if user_pda already in leaderboard
    let mut idx_in_board: Option<usize> = None;
    for (idx, pk) in master.top_depositors.iter().enumerate() {
        if *pk == depositor_pk {
            idx_in_board = Some(idx);
            break;
        }
    }

    match idx_in_board {
        Some(idx) => {
            master.top_depositor_counts[idx] = user_pda.daily_deposit_count;
            msg!(
                "Leaderboard update: existing idx {} pk {} new_count {}",
                idx,
                master.top_depositors[idx],
                master.top_depositor_counts[idx]
            );
        },
        None => {
            // Determine if user_pda should enter leaderboard (compare with min count)
            let mut min_idx: Option<usize> = None;
            let mut min_count: u32 = u32::MAX;
            for (i, count) in master.top_depositor_counts.iter().enumerate() {
                if *count < min_count {
                    min_count = *count;
                    min_idx = Some(i);
                }
            }

            if let Some(min_i) = min_idx {
                if user_pda.daily_deposit_count > min_count {
                    msg!(
                        "Leaderboard replacement: slot {} old_pk {} old_cnt {} -> new_pk {} new_cnt {}",
                        min_i,
                        master.top_depositors[min_i],
                        min_count,
                        depositor_pk,
                        user_pda.daily_deposit_count
                    );
                    master.top_depositors[min_i] = depositor_pk;
                    master.top_depositor_counts[min_i] = user_pda.daily_deposit_count;
                }
            }
        }
    }

    // ------------------ Milestone Bonus (every 2880th deposit) ------------------
    if master.last_deposit_id % 2880 == 0 {
        let bonus = calculate_percentage(amount, 2);
        if bonus > 0 {
        
            **master.to_account_info().try_borrow_mut_lamports()? -= bonus;
            **buyer.to_account_info().try_borrow_mut_lamports()? += bonus;
            msg!("Milestone bonus of {} lamports transferred to {} for deposit #{}", bonus, buyer.key(), master.last_deposit_id);
        }
    }

    user_pda.user_last_deposit_id += 1;
    let user_deposit_id = user_pda.user_last_deposit_id;
    msg!("user_pda deposit id: {}", user_pda.user_last_deposit_id);
    user_pda.total_deposited += amount;
    user_pda.user_address = buyer.key();
    user_pda.user_deposits.push(UserData {
        deposit_id: user_deposit_id, //FIXME: Add each user_pda deposit id only
        amount_deposited: amount,
        claimed: 0,
    });

    //Milestone-2 2.c If the depositor is one of the stakeholders in addr1, track their cumulative deposit count
    if let Some(addr_entry) = addresses.addr1.iter_mut().find(|a| a.address == buyer.key()) {
        addr_entry.deposit_count = addr_entry.deposit_count.saturating_add(1);
    }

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
