use anchor_lang::{
    prelude::*,
    solana_program::{program::invoke, system_instruction::transfer},
};

use crate::{events::FundPotEvent, CustomErrors, InitializeStakeHoldersAddresses};

pub fn process_fund_pot(ctx: Context<InitializeStakeHoldersAddresses>, pot_amount: u64) -> Result<()> {
    let master = &mut ctx.accounts.master;
    let signer = &ctx.accounts.signer;

    msg!("Instruction: FundPot");
    msg!("Signer: {}", signer.key());
    msg!("Master: {}", master.key());
    msg!("Expected Program ID: {}", ctx.program_id);

    // Check ownership
    if master.owner != signer.key() {
        msg!("Authority check failed: owner is not the signer.");
        return err!(CustomErrors::Unauthorized);
    }
    msg!("Authority check passed.");

    //  Check Game Status
    if master.winner_announced {
        msg!("Winner Already Announced.");
        return err!(CustomErrors::NoDepositAfterGameEnd);
    }

    // Log balances before transfer
    msg!(
        "Before transfer: Signer balance: {}",
        signer.to_account_info().lamports()
    );
    msg!(
        "Before transfer: Master balance: {}",
        master.to_account_info().lamports()
    );

    // Transfer lamports
    invoke(
        &transfer(&signer.key(), &master.key(), pot_amount),
        &[
            signer.to_account_info(),
            master.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
    )?;
    msg!("Lamport transfer successful.");

    // Update pot amount
    msg!("Master pot_amount before update: {}", master.pot_amount);
    master.pot_amount += pot_amount;
    msg!("Master pot_amount after update: {}", master.pot_amount);

    // Emit events
    emit!(FundPotEvent {
        from: signer.key(),
        to: master.key(),
        amount: pot_amount,
        pot_amount: master.pot_amount,
    });

    msg!(
        "Funded successfully! Pot amount is now: {}",
        master.pot_amount
    );
    Ok(())
}
