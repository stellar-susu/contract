#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, token, Address, Env, Vec, symbol_short,
};

#[contracttype]
#[derive(Clone)]
pub struct Circle {
    pub creator: Address,
    pub token: Address,
    pub contribution_amount: i128,
    pub max_members: u32,
    pub payout_interval: u64, // ledgers
    pub current_round: u32,
    pub total_pool: i128,
    pub members: Vec<Address>,
    pub defaulted: Vec<Address>,
}

#[contracttype]
pub enum DataKey {
    Circle,
    Paid(Address, u32), // (member, round)
}

#[contract]
pub struct CircleEscrow;

#[contractimpl]
impl CircleEscrow {
    /// Initialize the escrow circle.
    pub fn initialize(
        env: Env,
        creator: Address,
        token: Address,
        contribution_amount: i128,
        max_members: u32,
        payout_interval: u64,
    ) {
        creator.require_auth();
        assert!(
            !env.storage().instance().has(&DataKey::Circle),
            "already initialized"
        );
        let circle = Circle {
            creator,
            token,
            contribution_amount,
            max_members,
            payout_interval,
            current_round: 0,
            total_pool: 0,
            members: Vec::new(&env),
            defaulted: Vec::new(&env),
        };
        env.storage().instance().set(&DataKey::Circle, &circle);
    }

    /// Join the circle.
    pub fn join(env: Env, member: Address) {
        member.require_auth();
        let mut circle: Circle = env.storage().instance().get(&DataKey::Circle).unwrap();
        assert!(
            (circle.members.len() as u32) < circle.max_members,
            "circle full"
        );
        assert!(!circle.members.contains(&member), "already a member");
        circle.members.push_back(member.clone());
        env.storage().instance().set(&DataKey::Circle, &circle);
        env.events().publish((symbol_short!("joined"),), member);
    }

    /// Deposit contribution for the current round.
    pub fn deposit(env: Env, member: Address) {
        member.require_auth();
        let mut circle: Circle = env.storage().instance().get(&DataKey::Circle).unwrap();
        assert!(circle.members.contains(&member), "not a member");

        let round = circle.current_round;
        let paid_key = DataKey::Paid(member.clone(), round);
        assert!(
            !env.storage().instance().has(&paid_key),
            "already paid this round"
        );

        let amount = circle.contribution_amount;
        token::Client::new(&env, &circle.token).transfer(
            &member,
            &env.current_contract_address(),
            &amount,
        );

        circle.total_pool += amount;
        env.storage().instance().set(&DataKey::Circle, &circle);
        env.storage().instance().set(&paid_key, &true);
        env.events().publish((symbol_short!("deposit"),), (member, round, amount));
    }

    /// Release payout to the receiver for the current round and advance.
    pub fn release_payout(env: Env, receiver: Address) {
        let mut circle: Circle = env.storage().instance().get(&DataKey::Circle).unwrap();
        // Only creator can trigger payout
        circle.creator.require_auth();
        assert!(circle.members.contains(&receiver), "not a member");

        let payout = circle.total_pool;
        assert!(payout > 0, "nothing to pay out");

        token::Client::new(&env, &circle.token).transfer(
            &env.current_contract_address(),
            &receiver,
            &payout,
        );

        circle.total_pool = 0;
        circle.current_round += 1;
        env.storage().instance().set(&DataKey::Circle, &circle);
        env.events().publish((symbol_short!("payout"),), (receiver, payout));
    }

    /// Mark a member as defaulted for the current round.
    pub fn mark_default(env: Env, member: Address) {
        let mut circle: Circle = env.storage().instance().get(&DataKey::Circle).unwrap();
        circle.creator.require_auth();
        assert!(circle.members.contains(&member), "not a member");

        let round = circle.current_round;
        let paid_key = DataKey::Paid(member.clone(), round);
        assert!(
            !env.storage().instance().has(&paid_key),
            "member already paid"
        );
        if !circle.defaulted.contains(&member) {
            circle.defaulted.push_back(member.clone());
        }
        env.storage().instance().set(&DataKey::Circle, &circle);
        env.events().publish((symbol_short!("default"),), member);
    }

    /// Get circle state.
    pub fn get_circle(env: Env) -> Circle {
        env.storage().instance().get(&DataKey::Circle).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{
        testutils::Address as _,
        token::{Client as TokenClient, StellarAssetClient},
        Env,
    };

    fn setup() -> (Env, Address, Address, Address, Address) {
        let env = Env::default();
        env.mock_all_auths();

        let admin = Address::generate(&env);
        let token_id = env.register_stellar_asset_contract_v2(admin.clone()).address();
        let contract_id = env.register(CircleEscrow, ());
        let creator = Address::generate(&env);
        let member = Address::generate(&env);

        // Mint tokens to member
        StellarAssetClient::new(&env, &token_id).mint(&member, &1_000_000);

        (env, contract_id, token_id, creator, member)
    }

    #[test]
    fn test_join_and_deposit() {
        let (env, contract_id, token_id, creator, member) = setup();
        let client = CircleEscrowClient::new(&env, &contract_id);

        client.initialize(&creator, &token_id, &100_000, &5, &100);
        client.join(&member);
        client.deposit(&member);

        let circle = client.get_circle();
        assert_eq!(circle.total_pool, 100_000);
        assert_eq!(circle.members.len(), 1);
    }

    #[test]
    fn test_release_payout() {
        let (env, contract_id, token_id, creator, member) = setup();
        let client = CircleEscrowClient::new(&env, &contract_id);

        client.initialize(&creator, &token_id, &100_000, &5, &100);
        client.join(&member);
        client.deposit(&member);
        client.release_payout(&member);

        let circle = client.get_circle();
        assert_eq!(circle.total_pool, 0);
        assert_eq!(circle.current_round, 1);

        let balance = TokenClient::new(&env, &token_id).balance(&member);
        assert_eq!(balance, 1_000_000); // got back what they put in
    }

    #[test]
    fn test_mark_default() {
        let (env, contract_id, token_id, creator, member) = setup();
        let client = CircleEscrowClient::new(&env, &contract_id);

        client.initialize(&creator, &token_id, &100_000, &5, &100);
        client.join(&member);
        client.mark_default(&member);

        let circle = client.get_circle();
        assert_eq!(circle.defaulted.len(), 1);
    }
}
