On-Chain Savings Circles (SUSU) on Stellar

On-chain SUSU is a decentralized rotating savings and credit association (ROSCA) platform built on the Stellar Smart Contracts (Soroban)
 network.

It digitizes traditional community savings groups common across Africa and Asia:

Nigeria → Ajo / Esusu / Adashe
Ghana → Susu
Kenya → Chama
India/Pakistan → Committee
Philippines → Paluwagan

Members contribute fixed amounts periodically, and each cycle one member receives the pooled payout automatically through a trustless smart contract escrow.

Using Soroban Smart Contracts
 gives:

low fees
fast settlement
programmable escrow
wallet-native payments
transparent contribution history
automated payout logic

This is one of the strongest real-world DeFi use cases for Stellar because it directly mirrors existing informal finance systems already used by millions.

Core Idea

Example:

10 members join a circle.

Each contributes:

50 USDC weekly

Every week:

one member receives 500 USDC

The process continues until everyone has received one payout.

Smart contracts enforce:

contribution deadlines
payout rotation
penalties
escrow
voting/dispute handling
transparency

No central collector needed.

Why Stellar Is Perfect For This
Advantages
Fast Finality

Transactions settle in ~5 seconds.

Extremely Low Fees

Important for micro-savings users.

Stablecoin Native

Can use:

USDC
NGN stable assets
tokenized fiat
mobile-money backed assets
Soroban Smart Contracts

Allows:

escrow
automation
multisig
contribution tracking
rotating payouts
Mobile-Friendly

Can integrate:

Lobstr
Freighter
WalletConnect
mobile money rails
Real Financial Inclusion

This is not speculative DeFi.
It solves:

unbanked savings
cooperative finance
trust issues
fraud in informal groups
Project Vision

Create a decentralized cooperative finance protocol where:

users create savings circles
users join pools
smart contracts manage funds
payouts happen automatically
identity/reputation reduces defaults
circles become tokenized financial communities

Eventually:

credit scoring
lending
yield farming
insurance
DAO governance
can be layered on top.
Complete System Architecture
Frontend (React / Next.js)
│
├── Wallet Connection
├── Circle Dashboard
├── Contribution Tracking
├── Group Chat
├── Notifications
└── Analytics
        │
        ▼
Backend API Layer (Node.js/NestJS)
│
├── User Profiles
├── KYC/Identity
├── Scheduler
├── Notifications
├── Circle Metadata
├── Reputation Engine
└── Analytics DB
        │
        ▼
Soroban Smart Contracts (Rust)
│
├── Circle Factory
├── Circle Escrow
├── Rotation Logic
├── Contribution Verification
├── Penalty Engine
├── Voting System
└── Treasury
        │
        ▼
Stellar Network
│
├── USDC/XLM Assets
├── Wallets
├── Transaction Settlement
└── On-chain Records
Main Features
1. Circle Creation

Users create savings circles.

Parameters:

contribution amount
payout frequency
max members
asset type
payout order
penalties
private/public access

Example:

{
  "name": "Lagos Traders Circle",
  "members": 12,
  "weeklyContribution": "25 USDC",
  "rotationInterval": "7 days"
}
2. Joining Circles

Users:

connect wallet
deposit collateral (optional)
join circle
receive membership NFT/token

Membership token proves:

participation
payout status
reputation
3. Escrow Contributions

Every contribution goes into a smart contract vault.

No admin controls funds.

The contract:

tracks payments
validates deadlines
records participation
calculates penalties

Similar escrow systems are already being explored on Stellar/Soroban.

4. Automated Rotating Payouts

Core SUSU logic:

Week 1 → Member A gets payout
Week 2 → Member B gets payout
Week 3 → Member C gets payout

Contract automatically:

verifies all deposits
releases pooled funds
updates next cycle
5. Reputation System

Each user gets:

reliability score
default history
completed circles
payout success rate

This enables:

trusted circles
lending
undercollateralized participation
6. Penalty Engine

If members miss payments:

Options:

late fee
temporary freeze
collateral seizure
reputation reduction
DAO vote removal
7. Governance

Communities can vote on:

replacing defaulters
extending deadlines
emergency payouts
blacklisting users

DAO governance can use weighted voting.

8. Yield Generation (Advanced)

Idle funds can be:

deposited into Stellar DeFi vaults
routed into yield protocols
used for low-risk lending

Yield distributed among members.

This becomes:
“Yield-bearing SUSU.”

Smart Contract Architecture
Contract 1 — Circle Factory

Creates new circles.

Responsibilities
deploy new circle contracts
store metadata
maintain registry
Functions
create_circle()
get_circle()
list_circles()
Contract 2 — Circle Escrow

Main contract.

Stores
struct Circle {
    id: u64,
    creator: Address,
    members: Vec<Address>,
    contribution_amount: i128,
    payout_interval: u64,
    current_round: u32,
    current_receiver: Address,
    total_pool: i128,
}
Functions
join_circle()
deposit()
release_payout()
mark_default()
leave_circle()
Contract 3 — Rotation Engine

Determines:

payout order
round completion
member sequence

Supports:

random rotation
auction rotation
voting rotation
FIFO order
Contract 4 — Reputation Contract

Tracks:

trust scores
participation
payment history

Could become:

decentralized credit score
Folder Structure
stellar-susu/
│
├── contracts/
│   ├── circle_factory/
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── storage.rs
│   │   │   ├── events.rs
│   │   │   └── errors.rs
│   │   └── Cargo.toml
│   │
│   ├── circle_escrow/
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── payments.rs
│   │   │   ├── penalties.rs
│   │   │   ├── rotation.rs
│   │   │   └── storage.rs
│   │   └── Cargo.toml
│   │
│   └── reputation/
│       ├── src/
│       └── Cargo.toml
│
├── backend/
│   ├── src/
│   │   ├── api/
│   │   ├── scheduler/
│   │   ├── notifications/
│   │   ├── analytics/
│   │   └── db/
│
├── frontend/
│   ├── app/
│   ├── components/
│   ├── hooks/
│   ├── wallet/
│   └── services/
│
├── scripts/
├── tests/
├── docs/
└── README.md
Recommended Tech Stack
Layer	Tech
Smart Contracts	Rust + Soroban SDK
Frontend	Next.js + Tailwind
Backend	NestJS
Database	PostgreSQL
Wallet	Freighter / Lobstr
Notifications	Firebase
Indexing	Hubble / custom indexer
Storage	IPFS optional
Smart Contract Flow
Circle Lifecycle
Create Circle
    ↓
Members Join
    ↓
Members Deposit
    ↓
Escrow Validates
    ↓
Pool Completed
    ↓
Payout Released
    ↓
Next Round Starts
    ↓
Circle Ends
Example User Flow
Step 1

Alice creates a circle.

Step 2

10 members join.

Step 3

Each deposits 20 USDC weekly.

Step 4

Contract confirms all payments.

Step 5

Week's recipient receives 200 USDC automatically.

Step 6

Cycle repeats.

Database Schema
Users Table
users
- id
- wallet_address
- username
- reputation_score
- created_at
Circles Table
circles
- id
- creator
- contribution_amount
- frequency
- member_limit
- status
Contributions Table
contributions
- id
- user_id
- circle_id
- amount
- tx_hash
- paid_at
Revenue Model
Platform Fees

Example:

0.5% per payout
Premium Features
private circles
analytics
AI risk scoring
insured pools
Yield Sharing

Protocol earns percentage of generated yield.

DAO Treasury

Governance token economics.

Advanced Features
AI Fraud Detection

Detect:

coordinated defaults
fake wallets
Sybil attacks
Social Layer
group chat
contribution reminders
community governance
NFT Membership

Members receive NFTs representing:

rank
reliability
completed circles
Cross-border Savings

Diaspora groups can contribute globally.

Security Considerations
Important Risks
Member Default

Mitigation:

collateral
reputation
social staking
Smart Contract Exploits

Use:

audited contracts
OpenZeppelin Stellar libraries

OpenZeppelin Stellar Contracts

Sybil Attacks

Use:

phone verification
KYC optional
social graph validation
Payout Manipulation

Use deterministic rotation logic.

Example Soroban Pseudocode
pub fn contribute(env: Env, user: Address, amount: i128) {
    user.require_auth();

    let mut circle = get_circle(&env);

    token::transfer(
        &env,
        &user,
        &circle.contract_address,
        &amount
    );

    circle.total_pool += amount;

    save_circle(&env, &circle);
}
Deployment Flow
Install Rust
curl --proto '=https' --tlsv1.2 https://sh.rustup.rs -sSf | sh
Install Soroban CLI
cargo install soroban-cli
Build Contract
cargo build --target wasm32-unknown-unknown --release
Deploy
soroban contract deploy \
--wasm target/wasm32-unknown-unknown/release/circle.wasm \
--source alice
Best Assets To Use
Recommended
USDC
NGNC
stable fiat tokens

Avoid volatile assets for savings groups.

MVP Version
MVP Features
create circle
join circle
contribute
automatic payouts
wallet auth
contribution tracking

This alone is enough for hackathons and early launch.

Scaling Roadmap
Phase 1

Basic SUSU pools

Phase 2

Reputation + collateral

Phase 3

Yield aggregation

Phase 4

DAO governance

Phase 5

Cross-border remittances

Phase 6

On-chain credit scoring

Why This Can Become Huge

This directly targets:

Africa
informal finance
underbanked populations
diaspora communities
cooperative savings culture

Traditional SUSU systems suffer from:

fraud
organizer disappearance
lack of transparency

Blockchain removes those trust issues.

This is one of the few DeFi ideas with:

massive real-world adoption potential
cultural familiarity
practical utility
low onboarding friction
Useful Resources
Stellar Soroban
Stellar Smart Contract Docs
Soroban Authorization Guide

Community discussions around Soroban smart contracts and DeFi growth on Stellar show increasing interest in escrow, automation, and programmable finance use cases.