# GOGquest Whitepaper v1.0

> *"Corvus always collects."*

---

## Abstract

GOGquest is a decentralized bounty platform built on Solana. It enables trustless exchange of work for SOL through on-chain escrow, AI-powered evaluation, and permanent NFT proof-of-work records. The platform is governed by $GOG, a Solana-native token that aligns incentives between quest givers, hunters, and the protocol.

---

## 1. Problem

### 1.1 Freelance Is Broken

The traditional freelance market suffers from:

- **Platform rent** — centralized platforms extract 20–30% of transaction value
- **Payment delays** — net-30 or longer settlement cycles
- **Geographic barriers** — payment rails exclude large portions of global talent
- **Opaque disputes** — resolution processes favor platforms over workers
- **No portable reputation** — track records are siloed per platform

### 1.2 Web3 Bounties Have No Standard

Existing Web3 bounty systems lack:

- Standardized quest format and acceptance criteria
- Reliable evaluation mechanism
- Persistent, cross-platform reputation
- Automated settlement

---

## 2. Solution

GOGquest introduces three primitives:

### 2.1 On-Chain Escrow

SOL rewards are locked in a program-derived address (PDA) at quest creation. The quest giver's funds are never accessible to GOGquest — only the smart contract can release them. Settlement is instant and trustless.

### 2.2 Corvus AI Judge

Corvus evaluates submitted work against the quest's acceptance criteria. The verdict is binary: Gold (pass) or Grave (fail). This eliminates human arbitration delays and bias while providing consistent, criteria-based evaluation.

### 2.3 NFT Track Record

Every completed quest mints a permanent NFT card on Solana. Hunter card collections form a verifiable, chain-native portfolio that travels with the wallet address across all platforms.

---

## 3. Protocol Mechanics

### 3.1 Quest Lifecycle

```
create_quest → claim_quest → submit_quest → resolve_quest
     │               │              │              │
  Lock SOL      Assign to       Submit CID      Gold/Grave
  in PDA        hunter          on-chain        verdict
```

### 3.2 Rarity Assignment

Rarity is assigned automatically at quest creation based on reward size:

| Tier | SOL Range | Multiplier |
|------|-----------|-----------|
| Common | < 1 SOL | 1x |
| Rare | 1–5 SOL | 2x |
| Epic | 5–20 SOL | 4x |
| Legendary | 20+ SOL | 10x |

### 3.3 Corvus Evaluation

Corvus evaluates three criteria:

1. **Completeness** — does the deliverable address every stated requirement?
2. **Quality** — is the quality appropriate for the reward size?
3. **Timeliness** — was the submission made before the deadline?

All three must pass for a Gold verdict. Any failure results in Grave.

### 3.4 Dispute Window

Hunters holding ≥ 10,000 $GOG may invoke a 24-hour dispute window after a Grave verdict. A second Corvus evaluation runs with the hunter's rebuttal included. The second verdict is final.

---

## 4. $GOG Token

### 4.1 Overview

| Parameter | Value |
|-----------|-------|
| Name | GOGquest |
| Ticker | $GOG |
| Network | Solana |
| Total Supply | 1,000,000,000 |
| Decimals | 6 |
| Launch | pump.fun |

### 4.2 Allocation

| Pool | % | Amount | Notes |
|------|---|--------|-------|
| Public Launch | 40% | 400M | pump.fun fair launch |
| Liquidity | 25% | 250M | Locked at launch |
| Guild Treasury | 15% | 150M | Protocol development |
| Team | 10% | 100M | 12-month linear vesting |
| Waitlist Airdrop | 5% | 50M | Snapshot at launch |
| Marketing | 5% | 50M | Partnerships, KOLs |

### 4.3 Token Utility

| Use Case | Mechanism |
|----------|-----------|
| Quest fees | 1% of quest reward, payable in $GOG |
| Rarity boost | Stake $GOG to boost rarity tier by one level |
| Priority listing | Burn $GOG to pin quest to top of board for 24h |
| Dispute rights | Hold ≥ 10,000 $GOG to invoke dispute window |
| Governance | Vote on protocol parameters and fee rates |
| Hunter rank | $GOG holdings determine guild rank and badge |

---

## 5. Smart Contracts

### 5.1 Program Architecture

The GOGquest program is built with Anchor 0.31 on Solana. Core accounts:

- **QuestAccount** — stores quest metadata, reward amount, status, deadline
- **EscrowAccount** — PDA holding locked SOL for each quest
- **SubmissionAccount** — stores deliverable CID and verdict
- **HunterAccount** — aggregates hunter stats and card references

### 5.2 Instructions

| Instruction | Signer | Description |
|-------------|--------|-------------|
| `create_quest` | Quest Giver | Creates quest + escrow PDA |
| `claim_quest` | Hunter | Locks quest to claimant wallet |
| `submit_quest` | Hunter | Stores IPFS CID on-chain |
| `resolve_quest` | Corvus PDA | Releases or returns escrow |
| `cancel_quest` | Quest Giver | Returns SOL (unclaimed only) |
| `dispute_quest` | Hunter | Opens dispute window |

### 5.3 Security

- Quest giver cannot cancel after a hunter claims
- Corvus resolution is the only path to escrow release
- All PDA seeds are deterministic and verifiable
- Program will be audited before mainnet deployment

---

## 6. Roadmap

### Phase 0 — Foundation ✅
- Landing page, waitlist, documentation
- Quest board frontend
- Corvus AI judge (off-chain)
- Admin infrastructure

### Phase 1 — Launch
- $GOG token launch on pump.fun
- Waitlist airdrop distribution
- Community building

### Phase 2 — Quest Board Beta
- Full quest posting and submission flow
- Hunter profiles and card display
- Corvus AI evaluation live

### Phase 3 — On-Chain
- Anchor smart contract deployment (devnet)
- SOL escrow integration
- NFT card minting on completion

### Phase 4 — Mainnet
- Smart contract audit
- Mainnet deployment
- Full escrow and settlement live

### Phase 5 — Governance
- $GOG staking
- DAO proposal system
- Community-controlled treasury

---

## 7. Team

GOGquest is built by an independent developer with experience across multiple Solana token launches and full-stack Web3 products.

---

## 8. Disclaimer

This whitepaper is for informational purposes only. $GOG is a utility token, not a security. Participation in the GOGquest ecosystem carries risk. Do your own research.

---

*GOGquest v1.0 — gogquest.xyz*
