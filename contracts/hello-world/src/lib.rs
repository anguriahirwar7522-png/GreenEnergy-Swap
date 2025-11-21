#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Env, Address, String};

#[contracttype]
#[derive(Clone)]
pub struct Batch {
    pub id: u64,
    pub owner: Address,
    pub material_hash: String,
    pub origin: String,
    pub verified: bool,
    pub timestamp: u64,
}

#[contracttype]
pub enum BatchKey {
    Count,
    Record(u64),
}

#[contract]
pub struct EthicalSourcingLedger;

#[contractimpl]
impl EthicalSourcingLedger {
    // register a material batch with metadata hash and origin
    pub fn register_batch(env: Env, owner: Address, material_hash: String, origin: String) -> u64 {
        let mut count: u64 = env.storage().instance().get(&BatchKey::Count).unwrap_or(0);
        count = count.saturating_add(1);
        env.storage().instance().set(&BatchKey::Count, &count);

        let batch = Batch {
            id: count,
            owner: owner.clone(),
            material_hash,
            origin,
            verified: false,
            timestamp: env.ledger().timestamp(),
        };
        env.storage().instance().set(&BatchKey::Record(count), &batch);
        count
    }

    // mark a batch as verified by a verifier (in minimal version anyone can call; add access control in production)
    pub fn verify_batch(env: Env, id: u64) {
        let mut b: Batch = env.storage().instance().get(&BatchKey::Record(id)).expect("batch not found");
        assert!(!b.verified, "already verified");
        b.verified = true;
        env.storage().instance().set(&BatchKey::Record(id), &b);
    }

    // view batch details
    pub fn view_batch(env: Env, id: u64) -> Batch {
        env.storage().instance().get(&BatchKey::Record(id)).expect("batch not found")
    }
}
