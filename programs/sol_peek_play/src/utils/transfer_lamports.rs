use crate::CustomErrors;
use anchor_lang::prelude::*; // Import your errors here

pub fn transfer_lamports(from: &mut AccountInfo, to: &mut AccountInfo, amount: u64) -> Result<()> {
    // Ensure 'from' has enough lamports
    let from_balance = **from.try_borrow_mut_lamports()?;
    if from_balance < amount {
        return err!(CustomErrors::InsufficientFunds);
    }

    // Perform transfer
    **from.try_borrow_mut_lamports()? -= amount;
    **to.try_borrow_mut_lamports()? += amount;

    Ok(())
}
