use crate::{Addresses, Master, ADDRESSES_SEED, MASTER_SEED};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct Winner<'info> {
    #[account(
        mut,
        seeds = [MASTER_SEED.as_bytes()],
        bump,
    )]
    pub master: Account<'info, Master>,

    #[account(
        mut,
        seeds = [ADDRESSES_SEED.as_bytes()],
        bump,
    )]
    pub addresses: Account<'info, Addresses>,

    /// CHECK: This account is trusted and does not require type checks.
    #[account(mut)]
    pub last_depositor: AccountInfo<'info>,

    #[account(mut)]
    pub signer: Signer<'info>,
    pub system_program: Program<'info, System>,
}
