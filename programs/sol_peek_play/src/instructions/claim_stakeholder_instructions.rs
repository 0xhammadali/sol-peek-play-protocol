use anchor_lang::prelude::*;

use crate::{ events::ClaimEvent, CustomErrors, InitializeStakeHoldersAddresses };

/// Allows a single stakeholder (whose wallet is listed in `addresses.addr1`) to
/// claim their accumulated `claimable` amount.  The signer must be one of the
/// stakeholders; no owner permissions are required.
pub fn process_claim_stakeholder(ctx: Context<InitializeStakeHoldersAddresses>) -> Result<()> {
    let master = &mut ctx.accounts.master;
    let addresses = &mut ctx.accounts.addresses;
    let signer_key = ctx.accounts.signer.key();
    //TODO: Uncomment this for production ready code.
    // require!(master.game_started, CustomErrors::GameNotStarted);
    // require!(master.start_time > 0, CustomErrors::GameNotStarted);

    // Locate the stakeholder entry that matches the signer
    let addr_entry = addresses.addr1.iter_mut().find(|entry| entry.address == signer_key);

    match addr_entry {
        Some(entry) => {
            require!(entry.claimable > 0, CustomErrors::ZeroClaim);

            let amount = entry.claimable;
            msg!("Stakeholder amount to claim {}", amount);
            entry.claimable = 0; // clear before transfer to avoid double-spend

            // bookkeeping on master
            master.addr_one_amount = master.addr_one_amount
                .checked_sub(amount)
                .ok_or(CustomErrors::MathError)?;

            **master.to_account_info().try_borrow_mut_lamports()? -= amount;
            **ctx.accounts.signer.to_account_info().try_borrow_mut_lamports()? += amount;
            emit!(ClaimEvent {
                claimer: signer_key,
                amount,
            });

            msg!("Stakeholder {} claimed {} lamports", signer_key, amount);
            Ok(())
        }
        None => err!(CustomErrors::NotEligible),
    }
}
