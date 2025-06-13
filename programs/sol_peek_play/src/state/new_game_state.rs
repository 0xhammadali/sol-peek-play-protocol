use anchor_lang::prelude::*;

use super::{ Addresses, Master, GameState  };
use crate::constants::{ GAME_STATE_SEED };
// Updated Context
#[derive(Accounts)]
pub struct StartNewGame<'info> {
    #[account(mut)]
    pub master: Account<'info, Master>,
    #[account(
        mut,
        seeds = [GAME_STATE_SEED.as_bytes()],
        bump,
    )]
    pub game_state: Account<'info, GameState>,
    #[account(mut)]
    pub addresses: Account<'info, Addresses>,

    /// CHECK: This account is trusted and does not require type checks.
    #[account(mut)]
    pub addr2: AccountInfo<'info>,
    #[account(mut)]
    pub authority: Signer<'info>,
    ///CHECK:
    pub feed_account: AccountInfo<'info>,
    ///CHECK:
    pub chainlink_program: AccountInfo<'info>,
    pub system_program: Program<'info, System>,
}
