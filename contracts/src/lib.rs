//! Mutual Health Pool — a Soroban contract for a community health fund.
//!
//! Flow:
//! 1. `init` records the admin and the pool token (e.g. USDC). The token
//!    address is recorded at init because every contribution and payout is
//!    a real token transfer — the contract has to know which token to move.
//! 2. The admin calls `add_member` to enrol members. Only members can
//!    contribute, file claims, and vote.
//! 3. A member calls `contribute` to pay into the pool (a real token
//!    transfer from the member to the contract). Each member's total
//!    contributed is tracked.
//! 4. A member calls `file_claim` with an amount and a description of the
//!    medical bill. The amount may not exceed the current pool balance,
//!    so a claim can never promise money the pool does not have.
//! 5. Members call `vote` on a claim with `true` (approve) or `false`
//!    (decline). Both yes-votes and no-votes are counted, and the set of
//!    voters is stored on the claim itself, so each member gets exactly
//!    one vote per claim.
//! 6. Once yes-votes are a MAJORITY of enrolled members (more than half),
//!    anyone may call `payout`, which transfers the claim amount in the
//!    pool token from the contract to the claimant and marks the claim
//!    paid. A paid claim can never pay out again.
//!
//! Source only — this contract is NOT deployed anywhere, and no contract
//! address is claimed in this repo.

#![no_std]

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, token, Address, Env,
    Map, String, Vec,
};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Admin,
    Token,
    /// Map of member address -> total amount contributed.
    Members,
    NextClaimId,
    /// Map of claim id -> Claim.
    Claims,
}

/// A claim filed by a member. `voters` maps each member who has voted to
/// how they voted (`true` = approve, `false` = decline); it is stored on
/// the claim so one vote per member per claim can be enforced.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Claim {
    pub id: u32,
    pub claimant: Address,
    pub amount: i128,
    pub description: String,
    pub yes_votes: u32,
    pub no_votes: u32,
    pub paid: bool,
    pub voters: Map<Address, bool>,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum PoolError {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    AlreadyMember = 3,
    NotMember = 4,
    InvalidAmount = 5,
    ClaimNotFound = 6,
    AlreadyVoted = 7,
    ClaimTooLarge = 8,
    MajorityNotReached = 9,
    AlreadyPaid = 10,
}

#[contract]
pub struct HealthPool;

/// Emitted by `init`.
#[contractevent(topics = ["init"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PoolInitialized {
    #[topic]
    pub admin: Address,
    #[topic]
    pub token: Address,
}

/// Emitted by `add_member`.
#[contractevent(topics = ["member_added"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MemberAdded {
    #[topic]
    pub member: Address,
}

/// Emitted by `contribute`.
#[contractevent(topics = ["contributed"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Contributed {
    #[topic]
    pub member: Address,
    pub amount: i128,
}

/// Emitted by `file_claim`.
#[contractevent(topics = ["claim_filed"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClaimFiled {
    #[topic]
    pub claimant: Address,
    pub claim_id: u32,
    pub amount: i128,
}

/// Emitted by `vote`.
#[contractevent(topics = ["voted"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Voted {
    #[topic]
    pub voter: Address,
    pub claim_id: u32,
    pub approve: bool,
}

/// Emitted by `payout`.
#[contractevent(topics = ["claim_paid"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClaimPaid {
    #[topic]
    pub claimant: Address,
    pub claim_id: u32,
    pub amount: i128,
}

fn get_admin(env: &Env) -> Result<Address, PoolError> {
    env.storage()
        .instance()
        .get(&DataKey::Admin)
        .ok_or(PoolError::NotInitialized)
}

fn get_token(env: &Env) -> Result<Address, PoolError> {
    env.storage()
        .instance()
        .get(&DataKey::Token)
        .ok_or(PoolError::NotInitialized)
}

fn get_members(env: &Env) -> Map<Address, i128> {
    env.storage()
        .instance()
        .get(&DataKey::Members)
        .unwrap_or(Map::new(env))
}

fn get_claim(env: &Env, claim_id: u32) -> Result<Claim, PoolError> {
    let claims: Map<u32, Claim> = env
        .storage()
        .instance()
        .get(&DataKey::Claims)
        .unwrap_or(Map::new(env));
    claims.get(claim_id).ok_or(PoolError::ClaimNotFound)
}

fn set_claim(env: &Env, claim: &Claim) {
    let mut claims: Map<u32, Claim> = env
        .storage()
        .instance()
        .get(&DataKey::Claims)
        .unwrap_or(Map::new(env));
    claims.set(claim.id, claim.clone());
    env.storage().instance().set(&DataKey::Claims, &claims);
}

fn token_client(env: &Env) -> Result<token::Client<'_>, PoolError> {
    Ok(token::Client::new(env, &get_token(env)?))
}

fn pool_balance(env: &Env) -> Result<i128, PoolError> {
    let client = token_client(env)?;
    Ok(client.balance(&env.current_contract_address()))
}

#[contractimpl]
impl HealthPool {
    /// One-time setup: record the admin and the pool token. The admin
    /// must authorize the call.
    pub fn init(env: Env, admin: Address, token: Address) -> Result<(), PoolError> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(PoolError::AlreadyInitialized);
        }
        admin.require_auth();
        let storage = env.storage().instance();
        storage.set(&DataKey::Admin, &admin);
        storage.set(&DataKey::Token, &token);
        storage.set(&DataKey::Members, &Map::<Address, i128>::new(&env));
        storage.set(&DataKey::NextClaimId, &0u32);
        storage.set(&DataKey::Claims, &Map::<u32, Claim>::new(&env));
        PoolInitialized { admin, token }.publish(&env);
        Ok(())
    }

    /// Enrol a member. Admin only. A member may be enrolled only once.
    pub fn add_member(env: Env, member: Address) -> Result<(), PoolError> {
        let admin = get_admin(&env)?;
        admin.require_auth();
        let mut members = get_members(&env);
        if members.contains_key(member.clone()) {
            return Err(PoolError::AlreadyMember);
        }
        members.set(member.clone(), 0);
        env.storage().instance().set(&DataKey::Members, &members);
        MemberAdded { member }.publish(&env);
        Ok(())
    }

    /// Pay into the pool. Member only; the member must authorize the
    /// transfer. The amount is transferred in the pool token from the
    /// member to the contract, and the member's contributed total grows.
    pub fn contribute(env: Env, member: Address, amount: i128) -> Result<(), PoolError> {
        let _ = get_admin(&env)?;
        if amount <= 0 {
            return Err(PoolError::InvalidAmount);
        }
        let mut members = get_members(&env);
        let total = match members.get(member.clone()) {
            Some(t) => t,
            None => return Err(PoolError::NotMember),
        };
        member.require_auth();
        let client = token_client(&env)?;
        client.transfer(&member, &env.current_contract_address(), &amount);
        members.set(member.clone(), total + amount);
        env.storage().instance().set(&DataKey::Members, &members);
        Contributed { member, amount }.publish(&env);
        Ok(())
    }

    /// File a claim for a medical bill. Member only. The amount must be
    /// greater than 0 and no larger than the current pool balance, and
    /// the description (what the bill is for) is stored on the claim.
    /// Returns the new claim's id. The claim starts open, with 0 votes.
    pub fn file_claim(
        env: Env,
        member: Address,
        amount: i128,
        description: String,
    ) -> Result<u32, PoolError> {
        let _ = get_admin(&env)?;
        if amount <= 0 {
            return Err(PoolError::InvalidAmount);
        }
        if !get_members(&env).contains_key(member.clone()) {
            return Err(PoolError::NotMember);
        }
        member.require_auth();
        if amount > pool_balance(&env)? {
            return Err(PoolError::ClaimTooLarge);
        }
        let claim_id: u32 = env
            .storage()
            .instance()
            .get(&DataKey::NextClaimId)
            .unwrap_or(0);
        let claim = Claim {
            id: claim_id,
            claimant: member.clone(),
            amount,
            description,
            yes_votes: 0,
            no_votes: 0,
            paid: false,
            voters: Map::new(&env),
        };
        set_claim(&env, &claim);
        env.storage()
            .instance()
            .set(&DataKey::NextClaimId, &(claim_id + 1));
        ClaimFiled {
            claimant: member,
            claim_id,
            amount,
        }
        .publish(&env);
        Ok(claim_id)
    }

    /// Vote on an open claim: `approve = true` counts as a yes-vote,
    /// `false` as a no-vote. Member only, one vote per member per claim.
    /// Voting on a claim that has already been paid fails.
    pub fn vote(env: Env, voter: Address, claim_id: u32, approve: bool) -> Result<(), PoolError> {
        let _ = get_admin(&env)?;
        if !get_members(&env).contains_key(voter.clone()) {
            return Err(PoolError::NotMember);
        }
        voter.require_auth();
        let mut claim = get_claim(&env, claim_id)?;
        if claim.paid {
            return Err(PoolError::AlreadyPaid);
        }
        if claim.voters.contains_key(voter.clone()) {
            return Err(PoolError::AlreadyVoted);
        }
        if approve {
            claim.yes_votes += 1;
        } else {
            claim.no_votes += 1;
        }
        claim.voters.set(voter.clone(), approve);
        set_claim(&env, &claim);
        Voted {
            voter,
            claim_id,
            approve,
        }
        .publish(&env);
        Ok(())
    }

    /// Release a claim's funds. Anyone may trigger it, but it only
    /// succeeds once yes-votes are a MAJORITY of enrolled members (more
    /// than half). The claim amount is transferred in the pool token from
    /// the contract to the claimant, and the claim is marked paid.
    pub fn payout(env: Env, claim_id: u32) -> Result<(), PoolError> {
        let _ = get_admin(&env)?;
        let mut claim = get_claim(&env, claim_id)?;
        if claim.paid {
            return Err(PoolError::AlreadyPaid);
        }
        let member_count = get_members(&env).len();
        // Majority: yes_votes * 2 > member_count.
        if (claim.yes_votes as u64) * 2 <= member_count as u64 {
            return Err(PoolError::MajorityNotReached);
        }
        let client = token_client(&env)?;
        client.transfer(
            &env.current_contract_address(),
            &claim.claimant,
            &claim.amount,
        );
        claim.paid = true;
        set_claim(&env, &claim);
        ClaimPaid {
            claimant: claim.claimant,
            claim_id,
            amount: claim.amount,
        }
        .publish(&env);
        Ok(())
    }

    // -- Views --

    pub fn admin(env: Env) -> Result<Address, PoolError> {
        get_admin(&env)
    }

    pub fn token(env: Env) -> Result<Address, PoolError> {
        get_token(&env)
    }

    /// All enrolled members.
    pub fn members(env: Env) -> Result<Vec<Address>, PoolError> {
        let _ = get_admin(&env)?;
        let mut list = Vec::new(&env);
        for (member, _) in get_members(&env).iter() {
            list.push_back(member);
        }
        Ok(list)
    }

    /// Number of enrolled members.
    pub fn member_count(env: Env) -> Result<u32, PoolError> {
        let _ = get_admin(&env)?;
        Ok(get_members(&env).len())
    }

    /// Total amount a member has contributed. Fails for non-members.
    pub fn contributed(env: Env, member: Address) -> Result<i128, PoolError> {
        let _ = get_admin(&env)?;
        get_members(&env)
            .get(member)
            .ok_or(PoolError::NotMember)
    }

    /// Current pool balance: the contract's balance in the pool token.
    pub fn pool_balance(env: Env) -> Result<i128, PoolError> {
        pool_balance(&env)
    }

    /// A single claim by id.
    pub fn claim(env: Env, claim_id: u32) -> Result<Claim, PoolError> {
        get_claim(&env, claim_id)
    }

    /// Number of claims filed so far (also the next claim id).
    pub fn claim_count(env: Env) -> Result<u32, PoolError> {
        let _ = get_admin(&env)?;
        Ok(env
            .storage()
            .instance()
            .get(&DataKey::NextClaimId)
            .unwrap_or(0))
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::{Address as _, MockAuth, MockAuthInvoke};
    use soroban_sdk::{Env, IntoVal, String as SdkString};

    fn setup(env: &Env) -> (Address, HealthPoolClient<'_>, Address, Address) {
        env.mock_all_auths();
        let contract_id = env.register(HealthPool, ());
        let client = HealthPoolClient::new(env, &contract_id);
        let admin = Address::generate(env);
        let token_id = env.register_stellar_asset_contract_v2(admin.clone()).address();
        client.init(&admin, &token_id);
        (contract_id, client, admin, token_id)
    }

    /// Enrol `n` fresh members and fund each with `mint` tokens.
    fn add_members(env: &Env, client: &HealthPoolClient, token_id: &Address, n: usize, mint: i128) -> Vec<Address> {
        let sac_client = token::StellarAssetClient::new(env, token_id);
        let mut members = Vec::new(env);
        for _ in 0..n {
            let member = Address::generate(env);
            sac_client.mint(&member, &mint);
            client.add_member(&member);
            members.push_back(member);
        }
        members
    }

    #[test]
    fn init_stores_admin_and_token() {
        let env = Env::default();
        let (_, client, admin, token_id) = setup(&env);
        assert_eq!(client.admin(), admin);
        assert_eq!(client.token(), token_id);
    }

    #[test]
    fn init_twice_fails() {
        let env = Env::default();
        let (_, client, admin, token_id) = setup(&env);
        assert_eq!(
            client.try_init(&admin, &token_id),
            Err(Ok(PoolError::AlreadyInitialized))
        );
    }

    #[test]
    fn add_member_enrols_and_rejects_duplicates() {
        let env = Env::default();
        let (_, client, _, _) = setup(&env);
        let member = Address::generate(&env);
        client.add_member(&member);
        assert_eq!(client.member_count(), 1);
        assert_eq!(client.members().len(), 1);
        assert_eq!(client.contributed(&member), 0);
        assert_eq!(
            client.try_add_member(&member),
            Err(Ok(PoolError::AlreadyMember))
        );
        assert_eq!(client.member_count(), 1);
    }

    #[test]
    fn non_admin_cannot_add_members() {
        let env = Env::default();
        let contract_id = env.register(HealthPool, ());
        let client = HealthPoolClient::new(&env, &contract_id);
        let admin = Address::generate(&env);
        let token_id = env.register_stellar_asset_contract_v2(admin.clone()).address();
        // Init with only the admin's auth mocked, so the next call has no
        // admin authorization at all and require_auth must fail.
        client
            .mock_auths(&[MockAuth {
                address: &admin,
                invoke: &MockAuthInvoke {
                    contract: &contract_id,
                    fn_name: "init",
                    args: soroban_sdk::vec![
                        &env,
                        admin.clone().into_val(&env),
                        token_id.clone().into_val(&env)
                    ],
                    sub_invokes: &[],
                },
            }])
            .init(&admin, &token_id);
        let member = Address::generate(&env);
        assert!(client.try_add_member(&member).is_err());
        assert_eq!(client.member_count(), 0);
    }

    #[test]
    fn contribute_increases_pool_balance_and_member_total() {
        let env = Env::default();
        let (contract_id, client, _, token_id) = setup(&env);
        let members = add_members(&env, &client, &token_id, 1, 1_000_000);
        let member = members.get(0).unwrap();
        assert_eq!(client.pool_balance(), 0);
        client.contribute(&member, &250_000);
        assert_eq!(client.pool_balance(), 250_000);
        assert_eq!(client.contributed(&member), 250_000);
        assert_eq!(
            token::Client::new(&env, &token_id).balance(&contract_id),
            250_000
        );
        client.contribute(&member, &100_000);
        assert_eq!(client.pool_balance(), 350_000);
        assert_eq!(client.contributed(&member), 350_000);
    }

    #[test]
    fn contribute_zero_or_negative_fails() {
        let env = Env::default();
        let (_, client, _, token_id) = setup(&env);
        let members = add_members(&env, &client, &token_id, 1, 1_000_000);
        let member = members.get(0).unwrap();
        assert_eq!(
            client.try_contribute(&member, &0),
            Err(Ok(PoolError::InvalidAmount))
        );
        assert_eq!(
            client.try_contribute(&member, &-100),
            Err(Ok(PoolError::InvalidAmount))
        );
        assert_eq!(client.pool_balance(), 0);
    }

    #[test]
    fn non_member_cannot_contribute() {
        let env = Env::default();
        let (_, client, _, token_id) = setup(&env);
        let sac_client = token::StellarAssetClient::new(&env, &token_id);
        let outsider = Address::generate(&env);
        sac_client.mint(&outsider, &1_000_000);
        assert_eq!(
            client.try_contribute(&outsider, &100_000),
            Err(Ok(PoolError::NotMember))
        );
        assert_eq!(client.pool_balance(), 0);
    }

    #[test]
    fn file_claim_stores_claim() {
        let env = Env::default();
        let (_, client, _, token_id) = setup(&env);
        let members = add_members(&env, &client, &token_id, 2, 1_000_000);
        let claimant = members.get(0).unwrap();
        client.contribute(&members.get(0).unwrap(), &500_000);
        client.contribute(&members.get(1).unwrap(), &500_000);
        let id = client.file_claim(&claimant, &200_000, &SdkString::from_str(&env, "Emergency room visit"));
        assert_eq!(id, 0);
        assert_eq!(client.claim_count(), 1);
        let claim = client.claim(&0);
        assert_eq!(claim.claimant, claimant);
        assert_eq!(claim.amount, 200_000);
        assert_eq!(
            claim.description,
            SdkString::from_str(&env, "Emergency room visit")
        );
        assert_eq!(claim.yes_votes, 0);
        assert_eq!(claim.no_votes, 0);
        assert!(!claim.paid);
    }

    #[test]
    fn non_member_cannot_file_claim() {
        let env = Env::default();
        let (_, client, _, token_id) = setup(&env);
        let members = add_members(&env, &client, &token_id, 1, 1_000_000);
        client.contribute(&members.get(0).unwrap(), &500_000);
        let outsider = Address::generate(&env);
        assert_eq!(
            client.try_file_claim(&outsider, &100_000, &SdkString::from_str(&env, "Dental work")),
            Err(Ok(PoolError::NotMember))
        );
        assert_eq!(client.claim_count(), 0);
    }

    #[test]
    fn claim_larger_than_pool_balance_fails() {
        let env = Env::default();
        let (_, client, _, token_id) = setup(&env);
        let members = add_members(&env, &client, &token_id, 1, 1_000_000);
        let member = members.get(0).unwrap();
        client.contribute(&member, &100_000);
        assert_eq!(
            client.try_file_claim(&member, &100_001, &SdkString::from_str(&env, "Surgery")),
            Err(Ok(PoolError::ClaimTooLarge))
        );
        assert_eq!(client.claim_count(), 0);
        // Exactly the pool balance is allowed.
        let id = client.file_claim(&member, &100_000, &SdkString::from_str(&env, "Surgery"));
        assert_eq!(id, 0);
    }

    #[test]
    fn vote_counts_yes_and_no_votes() {
        let env = Env::default();
        let (_, client, _, token_id) = setup(&env);
        let members = add_members(&env, &client, &token_id, 3, 1_000_000);
        for m in members.iter() {
            client.contribute(&m, &100_000);
        }
        client.file_claim(&members.get(0).unwrap(), &50_000, &SdkString::from_str(&env, "Prescription"));
        client.vote(&members.get(0).unwrap(), &0, &true);
        client.vote(&members.get(1).unwrap(), &0, &true);
        client.vote(&members.get(2).unwrap(), &0, &false);
        let claim = client.claim(&0);
        assert_eq!(claim.yes_votes, 2);
        assert_eq!(claim.no_votes, 1);
    }

    #[test]
    fn vote_rejects_double_votes() {
        let env = Env::default();
        let (_, client, _, token_id) = setup(&env);
        let members = add_members(&env, &client, &token_id, 2, 1_000_000);
        for m in members.iter() {
            client.contribute(&m, &100_000);
        }
        client.file_claim(&members.get(0).unwrap(), &50_000, &SdkString::from_str(&env, "X-ray"));
        client.vote(&members.get(1).unwrap(), &0, &true);
        assert_eq!(
            client.try_vote(&members.get(1).unwrap(), &0, &false),
            Err(Ok(PoolError::AlreadyVoted))
        );
        let claim = client.claim(&0);
        assert_eq!(claim.yes_votes, 1);
        assert_eq!(claim.no_votes, 0);
    }

    #[test]
    fn non_member_cannot_vote() {
        let env = Env::default();
        let (_, client, _, token_id) = setup(&env);
        let members = add_members(&env, &client, &token_id, 2, 1_000_000);
        for m in members.iter() {
            client.contribute(&m, &100_000);
        }
        client.file_claim(&members.get(0).unwrap(), &50_000, &SdkString::from_str(&env, "Checkup"));
        let outsider = Address::generate(&env);
        assert_eq!(
            client.try_vote(&outsider, &0, &true),
            Err(Ok(PoolError::NotMember))
        );
        assert_eq!(client.claim(&0).yes_votes, 0);
    }

    #[test]
    fn vote_on_missing_claim_fails() {
        let env = Env::default();
        let (_, client, _, token_id) = setup(&env);
        let members = add_members(&env, &client, &token_id, 1, 1_000_000);
        assert_eq!(
            client.try_vote(&members.get(0).unwrap(), &99, &true),
            Err(Ok(PoolError::ClaimNotFound))
        );
    }

    #[test]
    fn payout_before_majority_fails() {
        let env = Env::default();
        let (_, client, _, token_id) = setup(&env);
        let members = add_members(&env, &client, &token_id, 2, 1_000_000);
        for m in members.iter() {
            client.contribute(&m, &500_000);
        }
        let claimant = members.get(0).unwrap();
        client.file_claim(&claimant, &200_000, &SdkString::from_str(&env, "Hospital bill"));
        // 1 of 2 yes-votes is not a majority (needs more than half).
        client.vote(&members.get(0).unwrap(), &0, &true);
        assert_eq!(
            client.try_payout(&0),
            Err(Ok(PoolError::MajorityNotReached))
        );
        assert!(!client.claim(&0).paid);
        assert_eq!(client.pool_balance(), 1_000_000);
    }

    #[test]
    fn payout_at_majority_moves_real_tokens_and_marks_paid() {
        let env = Env::default();
        let (contract_id, client, _, token_id) = setup(&env);
        let token_client = token::Client::new(&env, &token_id);
        let members = add_members(&env, &client, &token_id, 2, 1_000_000);
        for m in members.iter() {
            client.contribute(&m, &500_000);
        }
        let claimant = members.get(0).unwrap();
        // Claimant spent 500_000 contributing; balance is 500_000.
        assert_eq!(token_client.balance(&claimant), 500_000);
        client.file_claim(&claimant, &200_000, &SdkString::from_str(&env, "Hospital bill"));
        client.vote(&members.get(0).unwrap(), &0, &true);
        client.vote(&members.get(1).unwrap(), &0, &true);
        client.payout(&0);
        let claim = client.claim(&0);
        assert!(claim.paid);
        assert_eq!(token_client.balance(&claimant), 700_000);
        assert_eq!(token_client.balance(&contract_id), 800_000);
        assert_eq!(client.pool_balance(), 800_000);
    }

    #[test]
    fn majority_boundary_three_members_needs_two_yes_votes() {
        let env = Env::default();
        let (_, client, _, token_id) = setup(&env);
        let members = add_members(&env, &client, &token_id, 3, 1_000_000);
        for m in members.iter() {
            client.contribute(&m, &100_000);
        }
        let claimant = members.get(0).unwrap();
        client.file_claim(&claimant, &50_000, &SdkString::from_str(&env, "Lab tests"));
        client.vote(&members.get(0).unwrap(), &0, &true);
        // 1 of 3 is not a majority.
        assert_eq!(
            client.try_payout(&0),
            Err(Ok(PoolError::MajorityNotReached))
        );
        client.vote(&members.get(1).unwrap(), &0, &true);
        // 2 of 3 is a majority.
        client.payout(&0);
        assert!(client.claim(&0).paid);
    }

    #[test]
    fn double_payout_fails() {
        let env = Env::default();
        let (_, client, _, token_id) = setup(&env);
        let members = add_members(&env, &client, &token_id, 1, 1_000_000);
        let member = members.get(0).unwrap();
        client.contribute(&member, &500_000);
        client.file_claim(&member, &100_000, &SdkString::from_str(&env, "Dental work"));
        // Single member: 1 yes-vote is a majority of 1.
        client.vote(&member, &0, &true);
        client.payout(&0);
        assert_eq!(
            client.try_payout(&0),
            Err(Ok(PoolError::AlreadyPaid))
        );
        // Voting on a paid claim also fails.
        assert_eq!(
            client.try_vote(&member, &0, &true),
            Err(Ok(PoolError::AlreadyPaid))
        );
    }
}
