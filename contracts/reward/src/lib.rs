#![no_std]

use soroban_sdk::{contract, contractimpl, symbol_short, Address, Env, Symbol};

#[contract]
pub struct RewardContract;

#[contractimpl]
impl RewardContract {

    // User claims reward for an activity
    pub fn claim_engagement(env: Env, user: Address, activity: Symbol) -> i128 {

        let reward: i128 = if activity == symbol_short!("comment") {
            100
        } else if activity == symbol_short!("watch") {
            50
        } else if activity == symbol_short!("translate") {
            200
        } else {
            0
        };

        // Log event (very important for blockchain transparency)
        env.events().publish(
            (symbol_short!("reward"), user.clone()),
            reward
        );

        reward
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::testutils::Address as _;
    use soroban_sdk::{symbol_short, Address, Env};

    #[test]
    fn test_claim_engagement() {
        let env = Env::default();
        let user = Address::generate(&env);

        // Call your function
        let result = RewardContract::claim_engagement(env, user, symbol_short!("comment"));
        
        // Check result
        assert_eq!(result, 100);
    }
}