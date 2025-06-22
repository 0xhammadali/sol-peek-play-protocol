use anchor_lang::prelude::*;

use crate::{Addresses, Master,GameState, ADDRESSES_SEED, MASTER_SEED, GAME_STATE_SEED};

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = signer,
        space = 8 + Master::LEN,
        seeds = [MASTER_SEED.as_bytes()],
        bump,
    )]
    pub master: Account<'info, Master>,

    #[account(
        init,
        payer = signer,
        space = 8 + 9340,
        seeds = [ADDRESSES_SEED.as_bytes()],
        bump,
    )]
    pub addresses: Account<'info, Addresses>,
    #[account(
        init,
        payer = signer,
        space = 8 + GameState::LEN,
        seeds = [GAME_STATE_SEED.as_bytes()],
        bump,
    )]
    pub game_state: Account<'info, GameState>,

    ///CHECK:
    pub feed_account: AccountInfo<'info>,
    ///CHECK:
    pub chainlink_program: AccountInfo<'info>,

    #[account(mut)]
    pub signer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct InitializeStakeHoldersAddresses<'info> {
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

    #[account(mut)]
    pub signer: Signer<'info>,
    pub system_program: Program<'info, System>,
}
