use anchor_lang::prelude::*;

use crate::DynamicLenAccount;

#[account]
pub struct User {
    pub user_address: Pubkey,
    pub user_deposits: Vec<UserData>,
}

impl DynamicLenAccount for User {
    const MIN_LEN: usize = 4+4;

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
}

impl AddressData {
    pub const LEN: usize = 32 + 8 + 4;
}

#[cfg(test)]
mod tests {
    use anchor_lang::AnchorSerialize;

    use crate::{DynamicLenAccount, User, UserData};

    #[test]
    fn user_len() {
        let user = User {
            user_deposits: Vec::new(),
            user_address: anchor_lang::prelude::Pubkey::default(),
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
            user_address: anchor_lang::prelude::Pubkey::default(),
        };
        let expected_len = user.try_to_vec().unwrap().len();
        assert_eq!(user.len(), 6004);
        assert_eq!(user.len(), expected_len);
    }
}
