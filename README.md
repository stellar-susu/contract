# SUSU — On-Chain Rotating Savings on Stellar

Decentralized ROSCA (Rotating Savings and Credit Association) protocol built on **Stellar Soroban**. It digitizes traditional community savings groups — *Ajo, Esusu, Chama, Paluwagan* — through trustless smart contract escrow, automated payouts, and on-chain reputation.

No central organizer. No fraud. No disappearing funds.

---

## How It Works

1. A creator deploys a savings circle with a fixed contribution amount, member cap, and payout interval.
2. Members join and deposit their contribution each round into the escrow contract.
3. At the end of each round, the pooled funds are automatically released to the designated receiver.
4. The cycle repeats until every member has received a payout.
5. Reputation scores are updated based on payment behavior.

**Example:** 10 members × 50 USDC/week = 500 USDC payout per week for 10 weeks.

---

## Contracts

| Contract | Description |
|---|---|
| `circle_factory` | Registry for creating and listing savings circles |
| `circle_escrow` | Core escrow — handles joins, deposits, payouts, and defaults |
| `reputation` | On-chain trust scores per member (0–1000, default 100) |

### circle_factory
```
create_circle(creator, name, contribution_amount, max_members, payout_interval_days) → u32
get_circle(id) → CircleInfo
list_circles() → Vec<CircleInfo>
```

### circle_escrow
```
initialize(creator, token, contribution_amount, max_members, payout_interval)
join(member)
deposit(member)
release_payout(receiver)
mark_default(member)
get_circle() → Circle
```

### reputation
```
initialize(admin)
update_score(member, delta)   // admin only, clamped 0–1000
get_score(member) → i32       // default 100
```

---

## Project Structure

```
contracts/
├── circle_factory/
│   └── src/lib.rs
├── circle_escrow/
│   └── src/lib.rs
└── reputation/
    └── src/lib.rs
Cargo.toml          # workspace
```

---

## Getting Started

### Prerequisites

- [Rust](https://rustup.rs/) with `wasm32-unknown-unknown` target
- [Stellar CLI](https://developers.stellar.org/docs/tools/developer-tools/cli/stellar-cli)

```bash
rustup target add wasm32-unknown-unknown
cargo install --locked stellar-cli
```

### Build

```bash
cargo build
```

### Test

```bash
cargo test
```

All 8 tests should pass across the 3 contracts.

### Build for Deployment (WASM)

```bash
cargo build --target wasm32-unknown-unknown --release
```

### Deploy (Testnet)

```bash
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/circle_escrow.wasm \
  --source <your-account> \
  --network testnet
```

---

## Assets

Use stablecoins for savings circles:

- **USDC** — primary recommended asset
- **NGNC** — Nigerian Naira stable asset
- **XLM** — for low-value micro-savings

Avoid volatile assets.

---

## Roadmap

| Phase | Feature |
|---|---|
| ✅ 1 | Circle factory, escrow, reputation |
| 🔲 2 | Rotation engine (FIFO / random / auction) |
| 🔲 3 | Penalty engine (late fees, collateral seizure) |
| 🔲 4 | Governance & DAO voting |
| 🔲 5 | Yield aggregation on idle funds |
| 🔲 6 | Cross-border remittance & credit scoring |

---

## Security

- No admin controls user funds — escrow is fully contract-controlled.
- Auth required on all state-changing calls (`require_auth()`).
- Payout can only be triggered by the circle creator.
- Default tracking prevents double-marking and protects paying members.
- Contracts should be audited before mainnet deployment.

---

## Why Stellar

- ~5 second finality
- Sub-cent transaction fees — critical for micro-savings users
- Native USDC support
- Soroban enables programmable escrow and automation
- Mobile-friendly wallet ecosystem (Freighter, Lobstr)

---

## License

MIT
