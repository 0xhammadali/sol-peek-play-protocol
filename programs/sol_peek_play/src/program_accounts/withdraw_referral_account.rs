use anchor_lang::prelude::*;
use crate::{User,USER_SEED};
#[derive(Accounts)]
pub struct WithdrawReferralAllocation<'info> {
    #[account(mut)]
    pub claimer: Signer<'info>,

    #[account(
        mut,
        seeds = [
            USER_SEED.as_bytes(),
            &claimer.key().to_bytes()
        ],
        bump,
    )]
    pub claimer_pda: Account<'info, User>,
    pub system_program: Program<'info, System>,
}
