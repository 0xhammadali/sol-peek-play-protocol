use crate::{Addresses, Master, User, ADDRESSES_SEED, MASTER_SEED, USER_SEED, GAME_STATE_SEED};
use crate::state::GameState;
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct Depositor<'info> {
    #[account(
        mut,
        seeds = [MASTER_SEED.as_bytes()],
        bump,
    )]
    pub master: Account<'info, Master>,

    #[account(
        mut,
        seeds = [GAME_STATE_SEED.as_bytes()],
        bump,
    )]
    pub game_state: Account<'info, GameState>,

    #[account(
        init_if_needed,
        payer = buyer,
        space = 8 + 6200,
        seeds = [
            USER_SEED.as_bytes(),
            &buyer.key().to_bytes()
        ],
        bump,
    )]
    pub user_pda: Account<'info, User>,

    #[account(
        mut,
        seeds = [ADDRESSES_SEED.as_bytes()],
        bump,
    )]
    pub addresses: Account<'info, Addresses>,

    /// CHECK: This account is trusted and does not require type checks.
    #[account(mut)]
    pub addr2: AccountInfo<'info>,

    /// CHECK: This account is trusted and does not require type checks.
    #[account(mut)]
    pub addr3: AccountInfo<'info>,

    /// CHECK: This account is trusted and does not require type checks.
    #[account(mut)]
    pub addr4: AccountInfo<'info>,


    /// CHECK: Optional top depositor
    #[account(mut)]
    pub top_depositor_0: Option<UncheckedAccount<'info>>,

    /// CHECK: Optional top depositor
    #[account(mut)]
    pub top_depositor_1: Option<UncheckedAccount<'info>>,

    /// CHECK: Optional top depositor
    #[account(mut)]
    pub top_depositor_2: Option<UncheckedAccount<'info>>,
    /// CHECK: This is the Chainlink SOL/USD price feed account
    pub feed_account: AccountInfo<'info>,
    /// CHECK: This is the Chainlink program
    pub chainlink_program: AccountInfo<'info>,
    #[account(mut)]
    pub buyer: Signer<'info>,
    pub system_program: Program<'info, System>,
}
