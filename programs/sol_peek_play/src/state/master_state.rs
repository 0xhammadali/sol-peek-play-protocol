use anchor_lang::prelude::*;

use crate::{ AddressData, DynamicLenAccount };

#[account]
pub struct Master {
    pub end_sec: i64,
    pub start_sec: i64,
    pub start_time: i64,
    pub last_deposit_id: u32,
    pub deposit_amount: u64,
    pub total_deposited: u64,
    pub referral_amount: u64,
    pub pot_amount: u64,
    pub addr_one_amount: u64,
    pub owner: Pubkey,
    pub last_depositor: Pubkey,
    pub winner_announced: bool,
    pub game_started: bool,
    pub gas_fee: u64,
    pub total_percentage_distributed: f32,
}

impl Master {
    pub const LEN: usize = 8 + 8 + 8 + 4 + 8 + 8 + 8 + 8 + 8 + 32 + 32 + 1 + 1 + 8 + 4;
}

#[account]
pub struct Addresses {
    pub addr1: Vec<AddressData>,
    pub addr2: Pubkey,
    pub addr3: Pubkey,
    pub addr4: Pubkey,
}

impl Addresses {
    pub fn populate_addresses(&mut self, custom_addresses: &[Pubkey], custom_per: &[f32]) {
        for (index, address) in custom_addresses.iter().enumerate() {
            self.addr1.push(AddressData {
                address: *address,
                claimable: 0,
                per: custom_per[index],
            });
        }
    }
}

impl DynamicLenAccount for Addresses {
    const MIN_LEN: usize = 4 + 32 + 32 + 32;

    fn len(&self) -> usize {
        Self::MIN_LEN + self.addr1.len() * AddressData::LEN
    }
}

#[cfg(test)]
mod tests {
    use anchor_lang::{ prelude::Pubkey, AnchorSerialize };

    use crate::{ AddressData, Addresses, DynamicLenAccount, Master };

    #[test]
    pub fn master_len() {
        let master = Master {
            end_sec: 0,
            start_sec: 0,
            start_time: 0,
            last_deposit_id: 0,
            deposit_amount: 0,
            total_deposited: 0,
            referral_amount: 0,
            pot_amount: 0,
            addr_one_amount: 0,
            owner: Pubkey::default(),
            last_depositor: Pubkey::default(),
            winner_announced: false,
            game_started: false,
            gas_fee: 0,
            total_percentage_distributed: 0.0,
        };
        let expected_len = master.try_to_vec().unwrap().len();
        assert_eq!(Master::LEN, expected_len);
    }

    #[test]
    pub fn addresses_len() {
        let addresses = Addresses {
            addr1: Vec::new(),
            addr2: Pubkey::default(),
            addr3: Pubkey::default(),
            addr4: Pubkey::default(),
        };
        let expected_len = addresses.try_to_vec().unwrap().len();
        assert_eq!(addresses.len(), expected_len);
        assert_eq!(Addresses::MIN_LEN, expected_len);

        let address_data = AddressData {
            address: Pubkey::default(),
            claimable: 0,
            per: 0.0,
        };
        let amount = 210;
        let addresses = Addresses {
            addr1: vec![address_data; amount],
            addr2: Pubkey::default(),
            addr3: Pubkey::default(),
            addr4: Pubkey::default(),
        };
        let expected_len = addresses.try_to_vec().unwrap().len();
        assert_eq!(addresses.len(), expected_len);
        assert_eq!(addresses.len(), 9340);
    }
}
