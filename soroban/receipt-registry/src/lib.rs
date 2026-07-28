#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, symbol_short, Address, Env,
};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SettlementReceipt {
    pub id: u64,
    pub source_contract: Address,
    pub bill_id: u64,
    pub owner: Address,
    pub total: i128,
    pub ledger: u32,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    NextId,
    Receipt(u64),
}

#[contracterror]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReceiptError {
    ReceiptNotFound = 1,
    InvalidAmount = 2,
}

#[contract]
pub struct ReceiptRegistryContract;

#[contractimpl]
impl ReceiptRegistryContract {
    pub fn record_receipt(
        env: Env,
        source_contract: Address,
        bill_id: u64,
        owner: Address,
        total: i128,
    ) -> Result<u64, ReceiptError> {
        if total <= 0 {
            return Err(ReceiptError::InvalidAmount);
        }

        let id = env
            .storage()
            .persistent()
            .get::<DataKey, u64>(&DataKey::NextId)
            .unwrap_or(1);
        let receipt = SettlementReceipt {
            id,
            source_contract,
            bill_id,
            owner,
            total,
            ledger: env.ledger().sequence(),
        };

        env.storage()
            .persistent()
            .set(&DataKey::Receipt(id), &receipt);
        env.storage()
            .persistent()
            .set(&DataKey::NextId, &(id + 1));
        env.events()
            .publish((symbol_short!("receipt"), id), receipt);

        Ok(id)
    }

    pub fn get_receipt(env: Env, id: u64) -> Result<SettlementReceipt, ReceiptError> {
        env.storage()
            .persistent()
            .get(&DataKey::Receipt(id))
            .ok_or(ReceiptError::ReceiptNotFound)
    }
}

#[cfg(test)]
mod test {
    extern crate std;

    use super::*;
    use soroban_sdk::{testutils::Address as _, Env};

    #[test]
    fn records_and_reads_a_settlement_receipt() {
        let env = Env::default();
        let contract_id = env.register(ReceiptRegistryContract, ());
        let client = ReceiptRegistryContractClient::new(&env, &contract_id);
        let source = Address::generate(&env);
        let owner = Address::generate(&env);

        let receipt_id = client.record_receipt(&source, &42, &owner, &1_500);
        let receipt = client.get_receipt(&receipt_id);

        assert_eq!(receipt.id, 1);
        assert_eq!(receipt.bill_id, 42);
        assert_eq!(receipt.total, 1_500);
        assert_eq!(receipt.source_contract, source);
    }

    #[test]
    fn rejects_non_positive_receipt_amounts() {
        let env = Env::default();
        let contract_id = env.register(ReceiptRegistryContract, ());
        let client = ReceiptRegistryContractClient::new(&env, &contract_id);
        let source = Address::generate(&env);
        let owner = Address::generate(&env);

        assert_eq!(
            client.try_record_receipt(&source, &1, &owner, &0),
            Err(Ok(ReceiptError::InvalidAmount))
        );
    }
}
