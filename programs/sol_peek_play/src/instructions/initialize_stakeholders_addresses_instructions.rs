use anchor_lang::prelude::*;

use crate::{CustomErrors, InitializeStakeHoldersAddresses};

pub fn process_initialize_stakeholders_addresses(
    ctx: Context<InitializeStakeHoldersAddresses>,
    custom_addresses: Vec<Pubkey>,
    custom_per: Vec<f32>,
) -> Result<()> {
    let master = &mut ctx.accounts.master;
    let addresses = &mut ctx.accounts.addresses;

    // Check ownership
    if master.owner != ctx.accounts.signer.key() {
        msg!("Authority check failed: owner is not the signer.");
        return err!(CustomErrors::Unauthorized);
    }

    // Check if the lengths of the addresses and percentages match
    let num_addresses = custom_addresses.len();
    if num_addresses != custom_per.len() {
        msg!("Error: The number of addresses does not match the number of percentages");
        return Err(CustomErrors::LengthMismatch.into());
    }

    // Calculate the total percentage of the new addresses to be added
    let total_new_percentage: f32 = custom_per.iter().sum();

    // Check if adding these new percentages would exceed 100%
    if master.total_percentage_distributed + total_new_percentage > 100.0 {
        return err!(CustomErrors::PercentageOverflow);
    }

    // Update the total distributed percentage
    master.total_percentage_distributed += total_new_percentage;

    // Populate the addresses in addr1
    addresses.populate_addresses(&custom_addresses, &custom_per);

    msg!("Addresses set for wallet 1"); // Message will show up in the tx logs

    Ok(())
}
