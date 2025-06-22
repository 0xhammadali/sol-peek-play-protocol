use anchor_lang::prelude::*;
use crate::{ CustomErrors, events::UserDepositClaimEvent, ClaimUserDeposit };

pub fn process_claim_user_deposit(ctx: Context<ClaimUserDeposit>, deposit_id: u32) -> Result<()> {
    let master = &mut ctx.accounts.master;
    let user = &mut ctx.accounts.user;
    let claimer = ctx.accounts.claimer.key();
    require!(master.game_started, CustomErrors::GameNotStarted);
    require!(master.start_time > 0, CustomErrors::GameNotStarted);
    // Ensure claimer is the user account's authority
    require!(user.user_address == claimer, CustomErrors::Unauthorized);

    // Find deposit by ID
    let deposit = user.user_deposits.iter_mut().find(|d| d.deposit_id == deposit_id);

    if let Some(deposit) = deposit {
        let mut claimable = deposit.amount_deposited - deposit.claimed;
        let min_claimable = 10_000_000; // 0.01 SOL in lamports
        let master_balance = **master.to_account_info().lamports.borrow();

        require!(claimable > 0, CustomErrors::ZeroClaim);
        msg!("deposit.amount_deposited: {}", deposit.amount_deposited);
        msg!("deposit.claimed: {}", deposit.claimed);
        msg!("Claimable amount: {}", claimable);
        msg!("Minimum claimable (0.01 SOL): {}", min_claimable);
        msg!("Master balance: {}", master_balance);
        msg!("Claimer balance before: {}", **ctx.accounts.claimer.try_borrow_lamports()?);

        // Master must have enough to cover the claim
        require!(master_balance >= min_claimable, CustomErrors::InsufficientFunds);
       if master_balance < claimable {
        claimable = min_claimable;
        }
        // Enforce minimum claim of 0.01 SOL unless this is the final claim
        if claimable < min_claimable {
            require!(
                deposit.claimed + claimable == deposit.amount_deposited,
                CustomErrors::BelowMinimumClaim
            );
        }

        // Transfer lamports
        **master.to_account_info().try_borrow_mut_lamports()? -= claimable;
        **ctx.accounts.claimer.try_borrow_mut_lamports()? += claimable;

        // Update claimed amount
        deposit.claimed += claimable;

        emit!(UserDepositClaimEvent {
            claimer,
            amount: claimable,
            deposit_id,
        });

        Ok(())
    } else {
        msg!("No deposit found with ID: {}", deposit_id);
        err!(CustomErrors::NotEligible)
    }
}
