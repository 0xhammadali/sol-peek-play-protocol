use anchor_lang::prelude::*;

use crate::DynamicLenAccount;

#[account]
pub struct User {
    pub user_address: Pubkey,
    pub total_deposited: u64, // total amount deposited by the user
    pub referrer: Option<Pubkey>, // optional first-level referrer
    pub user_last_deposit_id: u32, // FIXME: Add new field to track the last deposit ID
    pub user_deposits: Vec<UserData>,
    // New fields for claim tracking
    pub referral_earned: u64, // total referral rewards earned
    pub referral_claimed: u64, // how much claimed so far
    // Daily tracking for leaderboard logic
    pub daily_deposit_count: u32,
    pub last_deposit_day: i64,
}

impl DynamicLenAccount for User {
    // 32 (user_address) + 8 (total_deposited) + 1 (option tag) + 32 (referrer) +
    // 4 (user_last_deposit_id) + 4 (vec length prefix) + 8 (referral_earned) + 8 (referral_claimed) +
    // 4 (daily_deposit_count) + 8 (last_deposit_day)
    const MIN_LEN: usize = 32 + 8 + 1 + 32 + 4 + 4 + 8 + 8 + 4 + 8;

    fn len(&self) -> usize {
        Self::MIN_LEN + self.user_deposits.len() * UserData::LEN
    }
}
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy)]
pub struct UserData {
    pub deposit_id: u32,
    pub amount_deposited: u64,
    pub claimed: u64,
}

impl UserData {
    pub const LEN: usize = 4 + 8 + 8;
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, Default)]
pub struct AddressData {
    pub address: Pubkey,
    pub claimable: u64,
    pub per: f32,
    pub deposit_count: u32,
}

impl AddressData {
    pub const LEN: usize = 32 + 8 + 4 + 4;
}

#[cfg(test)]
mod tests {
    use anchor_lang::AnchorSerialize;

    use crate::{ DynamicLenAccount, User, UserData };

    #[test]
    fn user_len() {
        let user = User {
            user_deposits: Vec::new(),
            total_deposited: 0,
            user_address: anchor_lang::prelude::Pubkey::default(),
            user_last_deposit_id: 0,
            referrer: None,
            referral_claimed: 0,
            referral_earned: 0,
            daily_deposit_count: 0,
            last_deposit_day: 0,
        };
        let expected_len = user.try_to_vec().unwrap().len();
        assert_eq!(user.len(), expected_len);
        assert_eq!(User::MIN_LEN, expected_len);

        let deposit = UserData {
            deposit_id: 0,
            amount_deposited: 0,
            claimed: 0,
        };
        let user = User {
            user_deposits: vec![deposit; 300],
            total_deposited: 0,
            user_last_deposit_id: 0,
            user_address: anchor_lang::prelude::Pubkey::default(),
            referral_claimed: 0,
            referral_earned: 0,
            referrer: None,
            daily_deposit_count: 0,
            last_deposit_day: 0,
        };
        let expected_len = user.try_to_vec().unwrap().len();
        assert_eq!(user.len(), expected_len);
    }
}
