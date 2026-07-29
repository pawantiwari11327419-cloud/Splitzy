#![no_std]

use soroban_sdk::{
    contract, contractclient, contracterror, contractimpl, contracttype, symbol_short, Address,
    Env, Vec,
};

#[contractclient(name = "ReceiptRegistryClient")]
pub trait ReceiptRegistry {
    fn record_receipt(
        env: Env,
        source_contract: Address,
        bill_id: u64,
        owner: Address,
        total: i128,
    ) -> u64;
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Bill {
    pub owner: Address,
    pub total: i128,
    pub paid_total: i128,
    pub participant_count: u32,
    pub settled: bool,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Participant {
    pub share: i128,
    pub paid: i128,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Bill(u64),
    Participant(u64, Address),
    Participants(u64),
}

#[contracterror]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SplitBillError {
    BillAlreadyExists = 1,
    BillNotFound = 2,
    ParticipantAlreadyExists = 3,
    ParticipantNotFound = 4,
    InvalidAmount = 5,
    BillAlreadySettled = 6,
    PaymentExceedsShare = 7,
    BillNotFullyPaid = 8,
    ParticipantAdditionAfterPayment = 9,
}

#[contract]
pub struct SplitBillContract;

#[contractimpl]
impl SplitBillContract {
    pub fn create_bill(
        env: Env,
        bill_id: u64,
        owner: Address,
        total: i128,
    ) -> Result<Bill, SplitBillError> {
        owner.require_auth();
        if total <= 0 {
            return Err(SplitBillError::InvalidAmount);
        }
        let key = DataKey::Bill(bill_id);
        if env.storage().persistent().has(&key) {
            return Err(SplitBillError::BillAlreadyExists);
        }
        let bill = Bill {
            owner,
            total,
            paid_total: 0,
            participant_count: 0,
            settled: false,
        };
        env.storage().persistent().set(&key, &bill);
        env.events()
            .publish((symbol_short!("bill_new"), bill_id), bill.clone());
        Ok(bill)
    }

    pub fn add_participant(
        env: Env,
        bill_id: u64,
        participant: Address,
        share: i128,
    ) -> Result<(), SplitBillError> {
        if share <= 0 {
            return Err(SplitBillError::InvalidAmount);
        }
        let mut bill = Self::load_bill(&env, bill_id)?;
        bill.owner.require_auth();
        if bill.settled {
            return Err(SplitBillError::BillAlreadySettled);
        }
        if bill.paid_total != 0 {
            return Err(SplitBillError::ParticipantAdditionAfterPayment);
        }
        let participant_key = DataKey::Participant(bill_id, participant.clone());
        if env.storage().persistent().has(&participant_key) {
            return Err(SplitBillError::ParticipantAlreadyExists);
        }
        let participants_key = DataKey::Participants(bill_id);
        let mut participants = env
            .storage()
            .persistent()
            .get::<DataKey, Vec<Address>>(&participants_key)
            .unwrap_or(Vec::new(&env));
        participants.push_back(participant.clone());
        bill.participant_count += 1;
        let base = bill.total / i128::from(bill.participant_count);
        let remainder = bill.total % i128::from(bill.participant_count);
        for index in 0..bill.participant_count {
            let address = participants.get(index).unwrap();
            let participant_share = base + if i128::from(index) < remainder { 1 } else { 0 };
            env.storage().persistent().set(
                &DataKey::Participant(bill_id, address),
                &Participant {
                    share: participant_share,
                    paid: 0,
                },
            );
        }
        env.storage()
            .persistent()
            .set(&participants_key, &participants);
        env.storage()
            .persistent()
            .set(&DataKey::Bill(bill_id), &bill);
        env.events()
            .publish((symbol_short!("part_add"), bill_id), participant);
        Ok(())
    }

    pub fn pay_share(
        env: Env,
        bill_id: u64,
        participant: Address,
        amount: i128,
    ) -> Result<Participant, SplitBillError> {
        participant.require_auth();
        if amount <= 0 {
            return Err(SplitBillError::InvalidAmount);
        }
        let mut bill = Self::load_bill(&env, bill_id)?;
        if bill.settled {
            return Err(SplitBillError::BillAlreadySettled);
        }
        let participant_key = DataKey::Participant(bill_id, participant.clone());
        let mut payment = env
            .storage()
            .persistent()
            .get::<DataKey, Participant>(&participant_key)
            .ok_or(SplitBillError::ParticipantNotFound)?;
        if payment.paid + amount > payment.share {
            return Err(SplitBillError::PaymentExceedsShare);
        }
        if bill.paid_total + amount > bill.total {
            return Err(SplitBillError::PaymentExceedsShare);
        }
        payment.paid += amount;
        bill.paid_total += amount;
        env.storage().persistent().set(&participant_key, &payment);
        env.storage()
            .persistent()
            .set(&DataKey::Bill(bill_id), &bill);
        env.events().publish(
            (symbol_short!("sharepay"), bill_id, participant),
            payment.clone(),
        );
        Ok(payment)
    }

    pub fn settle_bill(env: Env, bill_id: u64) -> Result<Bill, SplitBillError> {
        let mut bill = Self::load_bill(&env, bill_id)?;
        bill.owner.require_auth();
        if bill.settled {
            return Err(SplitBillError::BillAlreadySettled);
        }
        if bill.paid_total != bill.total {
            return Err(SplitBillError::BillNotFullyPaid);
        }
        bill.settled = true;
        env.storage()
            .persistent()
            .set(&DataKey::Bill(bill_id), &bill);
        env.events()
            .publish((symbol_short!("settled"), bill_id), bill.clone());
        Ok(bill)
    }

    pub fn settle_and_record(
        env: Env,
        bill_id: u64,
        receipt_registry: Address,
    ) -> Result<Bill, SplitBillError> {
        let bill = Self::settle_bill(env.clone(), bill_id)?;
        let receipt_id = ReceiptRegistryClient::new(&env, &receipt_registry).record_receipt(
            &env.current_contract_address(),
            &bill_id,
            &bill.owner,
            &bill.total,
        );
        env.events().publish(
            (symbol_short!("recorded"), bill_id),
            (receipt_registry, receipt_id),
        );
        Ok(bill)
    }

    pub fn get_bill(env: Env, bill_id: u64) -> Result<Bill, SplitBillError> {
        Self::load_bill(&env, bill_id)
    }

    pub fn get_participant(
        env: Env,
        bill_id: u64,
        participant: Address,
    ) -> Result<Participant, SplitBillError> {
        env.storage()
            .persistent()
            .get::<DataKey, Participant>(&DataKey::Participant(bill_id, participant))
            .ok_or(SplitBillError::ParticipantNotFound)
    }

    fn load_bill(env: &Env, bill_id: u64) -> Result<Bill, SplitBillError> {
        env.storage()
            .persistent()
            .get::<DataKey, Bill>(&DataKey::Bill(bill_id))
            .ok_or(SplitBillError::BillNotFound)
    }
}

#[cfg(test)]
mod test {
    extern crate std;
    use super::*;
    use soroban_sdk::{testutils::Address as _, Env};
    use splitzy_receipt_registry::{ReceiptRegistryContract, ReceiptRegistryContractClient};

    fn setup() -> (Env, Address, Address, Address) {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(SplitBillContract, ());
        let owner = Address::generate(&env);
        let participant = Address::generate(&env);
        (env, contract_id, owner, participant)
    }

    #[test]
    fn creates_a_bill_and_adds_a_participant() {
        let (env, contract_id, owner, participant) = setup();
        let client = SplitBillContractClient::new(&env, &contract_id);
        let bill = client.create_bill(&1, &owner, &1_000);
        assert_eq!(bill.total, 1_000);
        client.add_participant(&1, &participant, &1_000);
        assert_eq!(client.get_bill(&1).participant_count, 1);
    }

    #[test]
    fn records_payments_and_settles_a_bill() {
        let (env, contract_id, owner, participant) = setup();
        let client = SplitBillContractClient::new(&env, &contract_id);
        client.create_bill(&2, &owner, &500);
        client.add_participant(&2, &participant, &500);
        assert_eq!(client.pay_share(&2, &participant, &500).paid, 500);
        assert!(client.settle_bill(&2).settled);
    }

    #[test]
    fn refuses_to_settle_before_all_shares_are_paid() {
        let (env, contract_id, owner, participant) = setup();
        let client = SplitBillContractClient::new(&env, &contract_id);
        client.create_bill(&3, &owner, &600);
        client.add_participant(&3, &participant, &600);
        client.pay_share(&3, &participant, &300);
        assert_eq!(
            client.try_settle_bill(&3),
            Err(Ok(SplitBillError::BillNotFullyPaid))
        );
    }

    #[test]
    fn settles_and_records_a_receipt_through_another_contract() {
        let (env, contract_id, owner, participant) = setup();
        let receipt_registry_id = env.register(ReceiptRegistryContract, ());
        let client = SplitBillContractClient::new(&env, &contract_id);
        let registry = ReceiptRegistryContractClient::new(&env, &receipt_registry_id);

        client.create_bill(&4, &owner, &900);
        client.add_participant(&4, &participant, &900);
        client.pay_share(&4, &participant, &900);

        let bill = client.settle_and_record(&4, &receipt_registry_id);
        let receipt = registry.get_receipt(&1);

        assert!(bill.settled);
        assert_eq!(receipt.bill_id, 4);
        assert_eq!(receipt.total, 900);
        assert_eq!(receipt.source_contract, contract_id);
    }

    #[test]
    fn rebalances_5000_between_two_participants_and_tracks_exact_payments() {
        let (env, contract_id, owner, first) = setup();
        let second = Address::generate(&env);
        let client = SplitBillContractClient::new(&env, &contract_id);

        client.create_bill(&5, &owner, &5_000);
        client.add_participant(&5, &first, &5_000);
        client.add_participant(&5, &second, &2_500);

        assert_eq!(client.get_participant(&5, &first).share, 2_500);
        assert_eq!(client.get_participant(&5, &second).share, 2_500);
        client.pay_share(&5, &first, &2_500);
        client.pay_share(&5, &second, &2_500);
        assert_eq!(client.get_bill(&5).paid_total, 5_000);
    }

    #[test]
    fn splits_5000_evenly_between_ten_distinct_participants() {
        let (env, contract_id, owner, _) = setup();
        let client = SplitBillContractClient::new(&env, &contract_id);
        let mut participants = Vec::new(&env);
        client.create_bill(&6, &owner, &5_000);

        for _ in 0..10 {
            let participant = Address::generate(&env);
            client.add_participant(&6, &participant, &500);
            participants.push_back(participant);
        }

        let mut sum = 0;
        for participant in participants.iter() {
            let share = client.get_participant(&6, &participant).share;
            assert_eq!(share, 500);
            sum += share;
        }
        assert_eq!(sum, 5_000);
    }

    #[test]
    fn distributes_remainder_in_participant_order() {
        let (env, contract_id, owner, first) = setup();
        let second = Address::generate(&env);
        let third = Address::generate(&env);
        let client = SplitBillContractClient::new(&env, &contract_id);
        client.create_bill(&7, &owner, &10);
        client.add_participant(&7, &first, &10);
        client.add_participant(&7, &second, &5);
        client.add_participant(&7, &third, &3);

        let shares = [
            client.get_participant(&7, &first).share,
            client.get_participant(&7, &second).share,
            client.get_participant(&7, &third).share,
        ];
        assert_eq!(shares, [4, 3, 3]);
        assert_eq!(shares.iter().sum::<i128>(), 10);
    }

    #[test]
    fn rejects_duplicate_participants_and_additions_after_payment() {
        let (env, contract_id, owner, first) = setup();
        let second = Address::generate(&env);
        let client = SplitBillContractClient::new(&env, &contract_id);
        client.create_bill(&8, &owner, &100);
        client.add_participant(&8, &first, &100);

        assert_eq!(
            client.try_add_participant(&8, &first, &100),
            Err(Ok(SplitBillError::ParticipantAlreadyExists))
        );
        client.pay_share(&8, &first, &1);
        assert_eq!(
            client.try_add_participant(&8, &second, &50),
            Err(Ok(SplitBillError::ParticipantAdditionAfterPayment))
        );
    }

    #[test]
    fn rejects_participant_overpayment() {
        let (env, contract_id, owner, participant) = setup();
        let client = SplitBillContractClient::new(&env, &contract_id);
        client.create_bill(&9, &owner, &100);
        client.add_participant(&9, &participant, &100);

        assert_eq!(
            client.try_pay_share(&9, &participant, &101),
            Err(Ok(SplitBillError::PaymentExceedsShare))
        );
        assert_eq!(client.get_bill(&9).paid_total, 0);
    }
}
