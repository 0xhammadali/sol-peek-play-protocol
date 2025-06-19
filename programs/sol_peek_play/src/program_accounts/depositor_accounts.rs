use crate::{Addresses, Master, User, ADDRESSES_SEED, MASTER_SEED, USER_SEED};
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
    /// CHECK: Optional, validate manually in handler
    #[account(mut)]
    pub referred_by: Option<Account<'info, User>>,

    /// CHECK: Optional, validate manually in handler
    #[account(mut)]
    pub referred_by_referrer: Option<Account<'info, User>>,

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
    #[account(mut)]
    pub buyer: Signer<'info>,
    pub system_program: Program<'info, System>,
}
