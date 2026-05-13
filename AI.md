# AI.md — Integration Guide for stellar-susu

This document is the single source of truth for how the **backend** and **frontend** repos connect to the smart contracts in this repo. Keep this file in sync whenever contract interfaces change.

---

## Org Repos

| Repo | Purpose |
|---|---|
| `stellar-susu/contract` | Soroban smart contracts (this repo) |
| `stellar-susu/backend` | NestJS API — scheduler, notifications, user profiles, indexing |
| `stellar-susu/frontend` | Next.js app — wallet connection, circle dashboard, contributions |

---

## Network Config

| Key | Testnet | Mainnet |
|---|---|---|
| Network Passphrase | `Test SDF Network ; September 2015` | `Public Global Stellar Network ; September 2015` |
| RPC URL | `https://soroban-testnet.stellar.org` | `https://mainnet.stellar.validationcloud.io/v1/<key>` |
| Horizon URL | `https://horizon-testnet.stellar.org` | `https://horizon.stellar.org` |
| USDC Asset | `USDC:GBBD47IF6LWK7P7MDEVSCWR7DPUWV3NY3DTQEVFL4NAT4AQH3ZLLFLA5` | `USDC:GA5ZSEJYB37JRC5AVCIA5MOP4RHTM335X2KGX3IHOJAPP5RE34K4KZVN` |

---

## Deployed Contract IDs

> Update these after each deployment. Both backend and frontend read from here.

```env
# .env (backend) / .env.local (frontend)
NEXT_PUBLIC_NETWORK=testnet

CIRCLE_FACTORY_CONTRACT_ID=
CIRCLE_ESCROW_CONTRACT_ID=
REPUTATION_CONTRACT_ID=
```

---

## Contract Interfaces

### circle_factory

```typescript
// Create a new circle — called by backend scheduler or frontend directly
create_circle(
  creator: Address,
  name: String,
  contribution_amount: i128,   // in stroops (1 USDC = 10_000_000)
  max_members: u32,
  payout_interval_days: u32
) → u32  // returns circle id

get_circle(id: u32) → CircleInfo
list_circles() → CircleInfo[]
```

```typescript
// CircleInfo shape (for frontend/backend models)
interface CircleInfo {
  id: number;
  creator: string;        // Stellar address
  name: string;
  contribution_amount: bigint;
  max_members: number;
  payout_interval_days: number;
}
```

---

### circle_escrow

```typescript
initialize(
  creator: Address,
  token: Address,             // USDC contract address
  contribution_amount: i128,
  max_members: u32,
  payout_interval: u64        // in ledgers (1 ledger ≈ 5s)
)

join(member: Address)
deposit(member: Address)                  // member must approve token transfer first
release_payout(receiver: Address)         // creator only
mark_default(member: Address)             // creator only
get_circle() → Circle
```

```typescript
// Circle shape
interface Circle {
  creator: string;
  token: string;
  contribution_amount: bigint;
  max_members: number;
  payout_interval: bigint;
  current_round: number;
  total_pool: bigint;
  members: string[];
  defaulted: string[];
}
```

---

### reputation

```typescript
initialize(admin: Address)
update_score(member: Address, delta: i32)  // admin only
get_score(member: Address) → i32           // default 100, range 0–1000
```

---

## Backend Integration

The backend (`stellar-susu/backend`) is responsible for:

1. **Scheduler** — trigger `release_payout()` at the end of each round using a server keypair (circle creator key stored in secrets manager).
2. **Indexer** — listen to Soroban events (`joined`, `deposit`, `payout`, `default`, `score`) via Horizon event stream and write to PostgreSQL.
3. **Reputation updates** — call `update_score()` after each round based on payment behavior.
4. **REST API** — expose circle and member data to the frontend (cached from DB, not direct RPC on every request).

### Backend env vars

```env
STELLAR_NETWORK=testnet
SOROBAN_RPC_URL=https://soroban-testnet.stellar.org
HORIZON_URL=https://horizon-testnet.stellar.org
CREATOR_SECRET_KEY=S...          # server keypair for payout triggers
REPUTATION_ADMIN_SECRET_KEY=S... # keypair for reputation updates
CIRCLE_FACTORY_CONTRACT_ID=
CIRCLE_ESCROW_CONTRACT_ID=
REPUTATION_CONTRACT_ID=
DATABASE_URL=postgresql://...
```

### Soroban JS SDK (backend)

```bash
npm install @stellar/stellar-sdk
```

```typescript
import { Contract, SorobanRpc, TransactionBuilder, Networks, Keypair } from '@stellar/stellar-sdk';

const server = new SorobanRpc.Server(process.env.SOROBAN_RPC_URL);
const keypair = Keypair.fromSecret(process.env.CREATOR_SECRET_KEY);

// Example: trigger payout
const contract = new Contract(process.env.CIRCLE_ESCROW_CONTRACT_ID);
const account = await server.getAccount(keypair.publicKey());
const tx = new TransactionBuilder(account, { fee: '100', networkPassphrase: Networks.TESTNET })
  .addOperation(contract.call('release_payout', receiverAddress))
  .setTimeout(30)
  .build();

const prepared = await server.prepareTransaction(tx);
prepared.sign(keypair);
const result = await server.sendTransaction(prepared);
```

---

## Frontend Integration

The frontend (`stellar-susu/frontend`) is responsible for:

1. **Wallet connection** — Freighter or WalletConnect.
2. **Join & deposit** — user signs `join()` and `deposit()` transactions via wallet.
3. **Circle dashboard** — reads circle state from backend API (not direct RPC).
4. **Reputation display** — calls `get_score()` read-only via RPC.

### Frontend env vars

```env
NEXT_PUBLIC_NETWORK=testnet
NEXT_PUBLIC_SOROBAN_RPC_URL=https://soroban-testnet.stellar.org
NEXT_PUBLIC_CIRCLE_FACTORY_CONTRACT_ID=
NEXT_PUBLIC_CIRCLE_ESCROW_CONTRACT_ID=
NEXT_PUBLIC_REPUTATION_CONTRACT_ID=
NEXT_PUBLIC_API_URL=http://localhost:3001
```

### Freighter wallet (frontend)

```bash
npm install @stellar/freighter-api @stellar/stellar-sdk
```

```typescript
import { isConnected, getPublicKey, signTransaction } from '@stellar/freighter-api';
import { Contract, SorobanRpc, TransactionBuilder, Networks } from '@stellar/stellar-sdk';

// Join a circle
async function joinCircle(contractId: string) {
  const publicKey = await getPublicKey();
  const server = new SorobanRpc.Server(process.env.NEXT_PUBLIC_SOROBAN_RPC_URL);
  const account = await server.getAccount(publicKey);
  const contract = new Contract(contractId);

  const tx = new TransactionBuilder(account, { fee: '100', networkPassphrase: Networks.TESTNET })
    .addOperation(contract.call('join', publicKey))
    .setTimeout(30)
    .build();

  const prepared = await server.prepareTransaction(tx);
  const signed = await signTransaction(prepared.toXDR(), { network: 'TESTNET' });
  return server.sendTransaction(TransactionBuilder.fromXDR(signed, Networks.TESTNET));
}
```

---

## Event Reference

Both backend indexer and frontend listeners should watch for these contract events:

| Event | Contract | Payload | Trigger |
|---|---|---|---|
| `created` | circle_factory | `circle_id: u32` | New circle created |
| `joined` | circle_escrow | `member: Address` | Member joined |
| `deposit` | circle_escrow | `(member, round, amount)` | Contribution made |
| `payout` | circle_escrow | `(receiver, amount)` | Round payout released |
| `default` | circle_escrow | `member: Address` | Member marked defaulted |
| `score` | reputation | `(member, new_score)` | Reputation updated |

---

## Amount Conventions

All amounts are in **stroops** (the smallest unit):

| Asset | 1 unit | Stroops |
|---|---|---|
| XLM | 1 XLM | `10_000_000` |
| USDC | 1 USDC | `10_000_000` |

Always store and pass amounts as `i128` / `bigint`. Only convert to human-readable at the display layer.

---

## Deployment Checklist

- [ ] Build WASM: `cargo build --target wasm32-unknown-unknown --release`
- [ ] Deploy `reputation` → save contract ID
- [ ] Deploy `circle_factory` → save contract ID
- [ ] Deploy `circle_escrow` → save contract ID
- [ ] Update contract IDs in backend `.env` and frontend `.env.local`
- [ ] Initialize `reputation` with admin keypair
- [ ] Verify with `stellar contract invoke --id <id> -- get_score --member <address>`
