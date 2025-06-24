use anchor_lang::prelude::*;
use crate::{ CustomErrors, events::UserDepositClaimEvent, ClaimUserDeposit };

pub fn process_claim_user_deposit(ctx: Context<ClaimUserDeposit>) -> Result<()> {
    let master = &mut ctx.accounts.master;
    let user = &mut ctx.accounts.user;
    let claimer = ctx.accounts.claimer.key();
    ///FIXME: Uncomment this for production ready code.
    // require!(master.game_started, CustomErrors::GameNotStarted);
    // require!(master.start_time > 0, CustomErrors::GameNotStarted);
    // Ensure claimer is the user account's authority
    require!(user.user_address == claimer, CustomErrors::Unauthorized);
    let mut total_claimable =0;
    // ---------------- Referral pool share ----------------
    if master.total_referral_deposited > 0 && master.referral_amount > 0 {
        msg!("User deposits: {}", user.total_deposited);
        msg!("Referral pool: {}", master.referral_amount);
        msg!("Total deposits: {}", master.total_deposited);
        let entitlement: u128 = (user.total_deposited as u128)
            .saturating_mul(master.referral_amount as u128)
            .checked_div(master.total_deposited as u128)
            .unwrap_or(0);

        let user_share: u64 = entitlement
            .try_into()
            .unwrap_or(0u64)
            .saturating_sub(user.referral_claimed);
        msg!("User share: {}", user_share);
        total_claimable = user_share;
    }
    msg!("Referral Claimable: {}", total_claimable);

    let min_claimable = 10_000_000; // 0.01 SOL
    let master_balance = **master.to_account_info().lamports.borrow();

    require!(total_claimable > 0, CustomErrors::ZeroClaim);
    msg!("Claimable amount: {}", total_claimable);
    msg!("Minimum claimable (0.01 SOL): {}", min_claimable);
    msg!("Master balance: {}", master_balance);
    msg!("Claimer balance before: {}", **ctx.accounts.claimer.try_borrow_lamports()?);

    // Master must have enough to cover the claim
    require!(master_balance >= min_claimable, CustomErrors::InsufficientFunds);
    let claim_amount = if master_balance < total_claimable {
        min_claimable
    } else {
        total_claimable
    };

    // Transfer lamports
    **master.to_account_info().try_borrow_mut_lamports()? -= claim_amount;
    **ctx.accounts.claimer.try_borrow_mut_lamports()? += claim_amount;

    // Final bookkeeping after successful transfer
    master.referral_amount = master.referral_amount.saturating_sub(claim_amount);
    user.referral_claimed = user.referral_claimed.saturating_add(claim_amount);

    emit!(UserDepositClaimEvent {
        claimer,
        amount: claim_amount,
    });

    Ok(())
}
