#![no_std]

use soroban_sdk::{
    contract, contractimpl, Address, Env, Map
};

#[contract]
pub struct WalletContract;

#[contractimpl]
impl WalletContract {

    // Deposit funds
    pub fn deposit(env: Env, user: Address, amount: i128) {
        let mut balances: Map<Address, i128> =
            env.storage().instance().get(&"balances").unwrap_or(Map::new(&env));

        let current = balances.get(user.clone()).unwrap_or(0);
        balances.set(user.clone(), current + amount);

        env.storage().instance().set(&"balances", &balances);
    }

    // Withdraw funds
    pub fn withdraw(env: Env, user: Address, amount: i128) {
        let mut balances: Map<Address, i128> =
            env.storage().instance().get(&"balances").unwrap();

        let current = balances.get(user.clone()).unwrap_or(0);

        if current < amount {
            panic!("Not enough balance");
        }

        balances.set(user.clone(), current - amount);
        env.storage().instance().set(&"balances", &balances);
    }

    // Transfer between users
    pub fn transfer(env: Env, from: Address, to: Address, amount: i128) {
        let mut balances: Map<Address, i128> =
            env.storage().instance().get(&"balances").unwrap();

        let from_balance = balances.get(from.clone()).unwrap_or(0);

        if from_balance < amount {
            panic!("Insufficient balance");
        }

        let to_balance = balances.get(to.clone()).unwrap_or(0);

        balances.set(from.clone(), from_balance - amount);
        balances.set(to.clone(), to_balance + amount);

        env.storage().instance().set(&"balances", &balances);
    }

    // Check balance
    pub fn get_balance(env: Env, user: Address) -> i128 {
        let balances: Map<Address, i128> =
            env.storage().instance().get(&"balances").unwrap_or(Map::new(&env));

        balances.get(user).unwrap_or(0)
    }
}