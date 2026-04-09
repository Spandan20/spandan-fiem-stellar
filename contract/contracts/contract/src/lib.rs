#![no_std]

use soroban_sdk::{
    contract, contractimpl, contractevent,
    symbol_short, Env, Symbol, BytesN, Map
};

#[contract]
pub struct CrossChainBridge;

// ✅ Modern event definition
#[contractevent]
pub struct MessageSubmitted {
    pub source_chain: Symbol,
    pub tx_hash: BytesN<32>,
    pub payload: Symbol,
}

#[contractimpl]
impl CrossChainBridge {

    pub fn submit_message(
        env: Env,
        source_chain: Symbol,
        tx_hash: BytesN<32>,
        payload: Symbol,
    ) {
        let key = symbol_short!("msgs");

        let mut storage: Map<BytesN<32>, Symbol> =
            env.storage().instance().get(&key).unwrap_or(Map::new(&env));

        // Prevent duplicate submissions
        if storage.contains_key(tx_hash.clone()) {
            panic!("Message already submitted");
        }

        // ✅ FIX: clone payload
        storage.set(tx_hash.clone(), payload.clone());

        env.storage().instance().set(&key, &storage);

        // ✅ Modern event emit
        MessageSubmitted {
            source_chain,
            tx_hash,
            payload,
        }
        .publish(&env);
    }

    pub fn verify_message(env: Env, tx_hash: BytesN<32>) -> bool {
        let key = symbol_short!("msgs");

        let storage: Map<BytesN<32>, Symbol> =
            env.storage().instance().get(&key).unwrap_or(Map::new(&env));

        storage.contains_key(tx_hash)
    }

    pub fn get_message(env: Env, tx_hash: BytesN<32>) -> Symbol {
        let key = symbol_short!("msgs");

        let storage: Map<BytesN<32>, Symbol> =
            env.storage().instance().get(&key).unwrap_or(Map::new(&env));

        storage.get(tx_hash).unwrap()
    }
}