use anchor_lang::prelude::*;

use crate::{ events::ClaimEvent, utils::transfer_lamports, CustomErrors, InitializeAddresses };

/// @Notice:  Handles claims by users listed in addr1
//  Validates game state and allows each eligible address to claim a predefined amount.
pub fn process_claim_address_one(ctx: Context<InitializeAddresses>) -> Result<()> {
    let master = &mut ctx.accounts.master;
    let addresses = &mut ctx.accounts.addresses;
    let signer_key = ctx.accounts.signer.key();
    // FIXME: Ensure no claim before the game started 
    require!(master.game_started, CustomErrors::GameNotStarted);
    require!(master.start_time > 0, CustomErrors::GameNotStarted);
    // Find the address entry for the signer and claim the amount
    let address_data = addresses.addr1.iter_mut().find(|a| a.address == signer_key);

    match address_data {
        Some(address_data) => {
            if address_data.claimable > 0 {
                // Log claim details
                msg!(
                    "Claim successful: amount: {} claimer: {}",
                    address_data.claimable,
                    signer_key
                );

                // Decrease the amount from the master account
                master.addr_one_amount -= address_data.claimable;

                // Store the claim amount
                let claim_amount = address_data.claimable;
                address_data.claimable = 0;

                // Perform the lamport transfer using the utility function
                transfer_lamports(
                    &mut master.to_account_info(),
                    &mut ctx.accounts.signer.to_account_info(),
                    claim_amount
                )?;

                // Emit an event to record the claim action
                emit!(ClaimEvent {
                    claimer: signer_key,
                    amount: claim_amount,
                });

                Ok(())
            } else {
                // No claimable amount available
                msg!("No claimable amount available for {}", signer_key);
                err!(CustomErrors::ZeroClaim)
            }
        }
        None => {
            // Signer is not eligible (either not in the list or already claimed)
            msg!("Signer not found in addr1 array or already claimed");
            err!(CustomErrors::NotEligible)
        }
    }
}
