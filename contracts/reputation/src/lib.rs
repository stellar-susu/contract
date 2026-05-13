#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, symbol_short};

#[contracttype]
pub enum DataKey {
    Score(Address),
    Admin,
}

#[contract]
pub struct Reputation;

#[contractimpl]
impl Reputation {
    pub fn initialize(env: Env, admin: Address) {
        admin.require_auth();
        assert!(!env.storage().instance().has(&DataKey::Admin), "already init");
        env.storage().instance().set(&DataKey::Admin, &admin);
    }

    /// Update (or set) a member's reputation score. Only admin can call.
    pub fn update_score(env: Env, member: Address, delta: i32) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();

        let current: i32 = env
            .storage()
            .persistent()
            .get(&DataKey::Score(member.clone()))
            .unwrap_or(100); // default score 100

        let new_score = (current + delta).max(0).min(1000);
        env.storage()
            .persistent()
            .set(&DataKey::Score(member.clone()), &new_score);
        env.events()
            .publish((symbol_short!("score"),), (member, new_score));
    }

    /// Get a member's reputation score.
    pub fn get_score(env: Env, member: Address) -> i32 {
        env.storage()
            .persistent()
            .get(&DataKey::Score(member))
            .unwrap_or(100)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Env};

    #[test]
    fn test_default_score() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(Reputation, ());
        let client = ReputationClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let member = Address::generate(&env);
        client.initialize(&admin);

        assert_eq!(client.get_score(&member), 100);
    }

    #[test]
    fn test_update_score() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(Reputation, ());
        let client = ReputationClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let member = Address::generate(&env);
        client.initialize(&admin);

        client.update_score(&member, &50);
        assert_eq!(client.get_score(&member), 150);

        client.update_score(&member, &-200);
        assert_eq!(client.get_score(&member), 0); // clamped at 0
    }

    #[test]
    fn test_score_capped_at_1000() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(Reputation, ());
        let client = ReputationClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let member = Address::generate(&env);
        client.initialize(&admin);

        client.update_score(&member, &950);
        assert_eq!(client.get_score(&member), 1000); // clamped at 1000
    }
}
