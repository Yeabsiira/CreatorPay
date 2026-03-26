#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, Address, Env, Symbol, Vec, Map
};

#[contract]
pub struct BattleContract;

#[contracttype]
#[derive(Clone)]
pub struct Battle {
    pub creator1: Address,
    pub creator2: Address,
    pub votes1: i128,
    pub votes2: i128,
}

#[contractimpl]
impl BattleContract {

    // Create a new battle
    pub fn create_battle(env: Env, id: u32, creator1: Address, creator2: Address) {
        let mut battles: Map<u32, Battle> = env.storage().instance().get(&symbol_short!("battles")).unwrap_or(Map::new(&env));

        let battle = Battle {
            creator1,
            creator2,
            votes1: 0,
            votes2: 0,
        };

        battles.set(id, battle);
        env.storage().instance().set(&symbol_short!("battles"), &battles);
    }

    // Vote for a creator
    pub fn vote(env: Env, id: u32, voter: Address, vote_for: u32, amount: i128) {
        voter.require_auth();

        let mut battles: Map<u32, Battle> = env.storage().instance().get(&symbol_short!("battles")).unwrap();

        let mut battle = battles.get(id).unwrap();

        if vote_for == 1 {
            battle.votes1 += amount;
        } else {
            battle.votes2 += amount;
        }

        battles.set(id, battle);
        env.storage().instance().set(&symbol_short!("battles"), &battles);
    }

    // Get winner
    pub fn get_winner(env: Env, id: u32) -> Address {
        let battles: Map<u32, Battle> = env.storage().instance().get(&symbol_short!("battles")).unwrap();

        let battle = battles.get(id).unwrap();

        if battle.votes1 > battle.votes2 {
            battle.creator1
        } else {
            battle.creator2
        }
    }
}