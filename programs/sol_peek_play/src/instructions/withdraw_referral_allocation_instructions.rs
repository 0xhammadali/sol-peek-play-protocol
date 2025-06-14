use anchor_lang::prelude::*;
use crate::{
 CustomErrors, WithdrawReferralAllocation
};
pub fn process_withdraw_referral_allocation(ctx: Context<WithdrawReferralAllocation>) -> Result<()> {
  
let pda_lamports = **ctx.accounts.claimer_pda.to_account_info().lamports.borrow();
    let rent = Rent::get()?;
    let rent_exempt_minimum = rent.minimum_balance(ctx.accounts.claimer_pda.to_account_info().data_len());

    let transferable = pda_lamports.saturating_sub(rent_exempt_minimum);
    require!(transferable > 0, CustomErrors::NothingToWithdraw);

    **ctx.accounts.claimer_pda.to_account_info().try_borrow_mut_lamports()? -= transferable;
    **ctx.accounts.claimer.to_account_info().try_borrow_mut_lamports()? += transferable;

    Ok(())
}
