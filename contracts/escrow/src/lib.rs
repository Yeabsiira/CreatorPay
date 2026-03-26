#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, Address, Env, Map
};

#[contracttype]
pub struct Escrow {
    pub player1: Address,
    pub player2: Address,
    pub amount: i128,
    pub is_active: bool,
}

#[contract]
pub struct EscrowContract;

#[contractimpl]
impl EscrowContract {

    // Create escrow (lock funds)
    pub fn create_escrow(env: Env, id: u32, p1: Address, p2: Address, amount: i128) {
        let mut escrows: Map<u32, Escrow> =
            env.storage().instance().get(&"escrows").unwrap_or(Map::new(&env));

        let escrow = Escrow {
            player1: p1,
            player2: p2,
            amount,
            is_active: true,
        };

        escrows.set(id, escrow);
        env.storage().instance().set(&"escrows", &escrows);
    }

    // Release funds to winner
    pub fn release(env: Env, id: u32, winner: Address) {
        let mut escrows: Map<u32, Escrow> =
            env.storage().instance().get(&"escrows").unwrap();

        let mut escrow = escrows.get(id).unwrap();

        if !escrow.is_active {
            panic!("Escrow already completed");
        }

        // Mark as completed
        escrow.is_active = false;
        escrows.set(id, escrow);
        env.storage().instance().set(&"escrows", &escrows);

        // NOTE: In real app → transfer tokens here
        // For now we just simulate success
    }

    // View escrow
    pub fn get_escrow(env: Env, id: u32) -> Escrow {
        let escrows: Map<u32, Escrow> =
            env.storage().instance().get(&"escrows").unwrap();

        escrows.get(id).unwrap()
    }
}