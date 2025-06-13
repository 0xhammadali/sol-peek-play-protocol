use crate::{Master, User, MASTER_SEED, USER_SEED};
use anchor_lang::prelude::*;
#[derive(Accounts)]
pub struct ClaimUserDeposit<'info> {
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
            &claimer.key().to_bytes()
        ],
        bump,
    )]
    pub user: Account<'info, User>,

    #[account(mut)]
    pub claimer: Signer<'info>,

}
