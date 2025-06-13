use anchor_lang::prelude::*;

use crate::{events::ReferralClaimEvent, ClaimReferral, CustomErrors};
/// @Notice: Handles claims from referral rewards for specific deposits (identified by deposit_id)
/// Allows the program owner to authorize claims for specific deposit records
pub fn process_claim_referral(
    ctx: Context<ClaimReferral>,
    amount: u64,
    deposit_id: u32,
) -> Result<()> {
    let master = &mut ctx.accounts.master;
    let receiver_key = ctx.accounts.receiver.key();
    let user = &mut ctx.accounts.user;

    // Check ownership
    if master.owner != ctx.accounts.signer.key() {
        msg!("Authority check failed: owner is not the signer.");
        return err!(CustomErrors::Unauthorized);
    }

    if amount <= master.gas_fee {
        return err!(CustomErrors::LessAmountThanGasFees);
    }

    // Look for the deposit with the specified ID
    let deposit = user
        .user_deposits
        .iter_mut()
        .find(|d| d.deposit_id == deposit_id);

    // If the deposit is found, process the claim
    match deposit {
        Some(deposit) => {
            msg!(
                "Claim successful: amount: {} claimer: {}",
                amount,
                receiver_key
            );

            // Deduct from master referral amount
            master.referral_amount -= amount;

            // Update the deposit
            deposit.claimed += amount;

            // Perform the lamport transfer
            **master.to_account_info().try_borrow_mut_lamports()? -= amount - master.gas_fee;
            **ctx.accounts.receiver.try_borrow_mut_lamports()? += amount - master.gas_fee;
            **master.to_account_info().try_borrow_mut_lamports()? -= master.gas_fee;
            **ctx.accounts.signer.try_borrow_mut_lamports()? += master.gas_fee;

            // Emit an event for the claim
            emit!(ReferralClaimEvent {
                receiver: receiver_key,
                amount,
                deposit_id,
            });

            Ok(())
        }
        None => {
            // No deposit found with the specified ID
            msg!("Signer not found in user deposits or already claimed");
            err!(CustomErrors::NotEligible)
        }
    }
}
