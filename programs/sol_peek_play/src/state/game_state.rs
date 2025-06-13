use anchor_lang::prelude::*;


#[account]
pub struct GameState {
    pub game_timer: i64,
    pub game_round: u64,
    pub last_sol_high: i128,
}

impl GameState {
    pub const LEN: usize =
        8 + // discriminator
        8 + // game_timer
        8 + //game_round
        16; // last_sol_high
}
