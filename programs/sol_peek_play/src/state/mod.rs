pub mod master_state;
pub mod new_game_state;
pub mod user_state;
pub mod game_state;

pub use master_state::*;
pub use new_game_state::*;
pub use user_state::*;
pub use game_state::*;
pub trait DynamicLenAccount {
    const MIN_LEN: usize;

    fn len(&self) -> usize;
}
