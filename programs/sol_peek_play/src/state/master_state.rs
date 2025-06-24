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
    pub total_referral_deposited: u64,
    pub pot_amount: u64,
    pub addr_one_amount: u64,
    pub owner: Pubkey,
    pub last_depositor: Pubkey,
    pub winner_announced: bool,
    pub game_started: bool,
    pub gas_fee: u64,
    pub total_percentage_distributed: f32,
    pub current_day: i64,
    pub day_total_deposit: u64,
    pub top_depositors: [Pubkey; 3],
    pub top_depositor_amounts: [u64; 3], // optional: helpful for sorting
    pub top_depositor_counts: [u32; 3],
}

impl Master {
    // Account discriminator (8) + field sizes
    pub const LEN: usize = 8  // discriminator
        + 8 + 8 + 8          // end_sec, start_sec, start_time
        + 4                  // last_deposit_id
        + 8                  // deposit_amount
        + 8                  // total_deposited
        + 8                  // referral_amount
        + 8                  // total_referral_deposited (NEW)
        + 8                  // pot_amount
        + 8                  // addr_one_amount
        + 32 + 32            // owner, last_depositor
        + 1 + 1              // winner_announced, game_started
        + 8                  // gas_fee
        + 4                  // total_percentage_distributed
        + 8                  // current_day
        + 8                  // day_total_deposit
        + (32 * 3)           // top_depositors
        + (8 * 3)            // top_depositor_amounts
        + (4 * 3);           // top_depositor_counts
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
                deposit_count: 0,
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
            total_referral_deposited: 0,
            pot_amount: 0,
            addr_one_amount: 0,
            owner: Pubkey::default(),
            last_depositor: Pubkey::default(),
            winner_announced: false,
            game_started: false,
            gas_fee: 0,
            total_percentage_distributed: 0.0,
            current_day: 0,
            day_total_deposit: 0,
            top_depositors: [Pubkey::default(); 3],
            top_depositor_amounts:[0; 3],
            top_depositor_counts: [0; 3],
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
            deposit_count: 0,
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
        assert_eq!(addresses.len(), 10180);
    }
}
