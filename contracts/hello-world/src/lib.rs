#![no_std]
use soroban_sdk::{contract, contractimpl, symbol_short, Address, Env, Map};

#[contract]
pub struct Contract;

#[contractimpl]
impl Contract {
    // Add savings
    pub fn add_savings(env: Env, address: Address, amount: i128) {
        let key = symbol_short!("savings");
        let mut savings_map: Map<Address, i128> = env
            .storage()
            .instance()
            .get(&key)
            .unwrap_or(Map::new(&env));
        
        let current = savings_map.get(address.clone()).unwrap_or(0);
        savings_map.set(address.clone(), current + amount);
        env.storage().instance().set(&key, &savings_map);
    }

    // Get savings
    pub fn get_savings(env: Env, address: Address) -> i128 {
        let key = symbol_short!("savings");
        let savings_map: Map<Address, i128> = env
            .storage()
            .instance()
            .get(&key)
            .unwrap_or(Map::new(&env));
        
        savings_map.get(address).unwrap_or(0)
    }
}
