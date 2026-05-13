#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, String, Vec, symbol_short};

#[contracttype]
#[derive(Clone)]
pub struct CircleInfo {
    pub id: u32,
    pub creator: Address,
    pub name: String,
    pub contribution_amount: i128,
    pub max_members: u32,
    pub payout_interval_days: u32,
}

#[contracttype]
pub enum DataKey {
    Circle(u32),
    Count,
}

#[contract]
pub struct CircleFactory;

#[contractimpl]
impl CircleFactory {
    /// Create a new circle and return its id.
    pub fn create_circle(
        env: Env,
        creator: Address,
        name: String,
        contribution_amount: i128,
        max_members: u32,
        payout_interval_days: u32,
    ) -> u32 {
        creator.require_auth();

        let id: u32 = env.storage().instance().get(&DataKey::Count).unwrap_or(0);
        let circle = CircleInfo {
            id,
            creator,
            name,
            contribution_amount,
            max_members,
            payout_interval_days,
        };
        env.storage().instance().set(&DataKey::Circle(id), &circle);
        env.storage().instance().set(&DataKey::Count, &(id + 1));
        env.events().publish((symbol_short!("created"),), id);
        id
    }

    /// Get a circle by id.
    pub fn get_circle(env: Env, id: u32) -> CircleInfo {
        env.storage()
            .instance()
            .get(&DataKey::Circle(id))
            .expect("circle not found")
    }

    /// List all circles (up to count).
    pub fn list_circles(env: Env) -> Vec<CircleInfo> {
        let count: u32 = env.storage().instance().get(&DataKey::Count).unwrap_or(0);
        let mut list = Vec::new(&env);
        for i in 0..count {
            if let Some(c) = env.storage().instance().get(&DataKey::Circle(i)) {
                list.push_back(c);
            }
        }
        list
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Env, String};

    #[test]
    fn test_create_and_get_circle() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(CircleFactory, ());
        let client = CircleFactoryClient::new(&env, &contract_id);

        let creator = Address::generate(&env);
        let id = client.create_circle(
            &creator,
            &String::from_str(&env, "Lagos Traders"),
            &50_000_000,
            &10,
            &7,
        );
        assert_eq!(id, 0);

        let circle = client.get_circle(&0);
        assert_eq!(circle.id, 0);
        assert_eq!(circle.max_members, 10);
        assert_eq!(circle.contribution_amount, 50_000_000);
    }

    #[test]
    fn test_list_circles() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(CircleFactory, ());
        let client = CircleFactoryClient::new(&env, &contract_id);

        let creator = Address::generate(&env);
        client.create_circle(&creator, &String::from_str(&env, "A"), &100, &5, &7);
        client.create_circle(&creator, &String::from_str(&env, "B"), &200, &5, &14);

        let list = client.list_circles();
        assert_eq!(list.len(), 2);
    }
}
