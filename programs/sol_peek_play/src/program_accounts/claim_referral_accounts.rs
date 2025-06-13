use crate::{Master, User, MASTER_SEED, USER_SEED};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct ClaimReferral<'info> {
    #[account(
        mut,
        seeds = [MASTER_SEED.as_bytes()],
        bump,
    )]
    pub master: Account<'info, Master>,

    #[account(
        mut,
        seeds = [
            USER_SEED.as_bytes(),
            &receiver.key().to_bytes()
        ],
        bump,
    )]
    pub user: Account<'info, User>,

    /// CHECK: This account is trusted and does not require type checks.
    #[account(mut)]
    pub receiver: AccountInfo<'info>,

    #[account(mut)]
    pub signer: Signer<'info>,
    pub system_program: Program<'info, System>,
}
