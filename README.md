# ⬡ GOGquest — Gold or Grave

> Decentralized bounty hunting on Solana. Post quests, lock SOL in escrow, let Corvus AI judge the work. Every quest ends in Gold or Grave.

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Solana](https://img.shields.io/badge/Chain-Solana-9945FF)](https://solana.com)
[![Token](https://img.shields.io/badge/Token-%24GOG-c8960a)](https://gogquest.xyz)

---

## What is GOGquest?

GOGquest is a decentralized bounty board built on Solana. Anyone can post a quest — a task with a real SOL reward locked in escrow. Hunters browse the board, claim quests, complete work, and get paid on-chain.

**Corvus** — GOGquest's AI judge — evaluates every submission. The verdict is binary: **Gold** (pass) or **Grave** (fail). No negotiation.

---

## How It Works

```
Quest Giver                    Hunter                      Corvus
     │                            │                           │
     ├─ Post quest                │                           │
     ├─ Lock SOL in escrow        │                           │
     │                            ├─ Browse board             │
     │                            ├─ Claim quest              │
     │                            ├─ Complete work            │
     │                            ├─ Submit deliverable       │
     │                            │                           ├─ Evaluate
     │                            │                           ├─ Verdict: Gold / Grave
     │◄── SOL returned (Grave) ───┤◄── SOL released (Gold) ──┤
```

---

## Features

- **On-chain escrow** — SOL locked at quest creation, released or returned by smart contract
- **AI evaluation** — Corvus judges submissions against acceptance criteria
- **Rarity system** — Common / Rare / Epic / Legendary based on reward size
- **NFT cards** — every completed quest mints a permanent proof-of-work card
- **Hunter profiles** — verifiable track record tied to wallet address
- **$GOG token** — fee reduction, rarity boost, governance, dispute rights

---

## Rarity Tiers

| Tier | Reward | Card Art |
|------|--------|----------|
| Common | 0.1 – 1 SOL | Parchment, sepia |
| Rare | 1 – 5 SOL | Blue-tinted, foil accents |
| Epic | 5 – 20 SOL | Purple glow, animated border |
| Legendary | 20+ SOL | Gold foil, particle effects |

---

## $GOG Token

| Parameter | Value |
|-----------|-------|
| Name | GOGquest |
| Ticker | $GOG |
| Network | Solana |
| Supply | 1,000,000,000 |
| Launch | pump.fun |
| CA | TBA |

### Allocation

| Pool | % |
|------|---|
| Public Launch (pump.fun) | 40% |
| Liquidity | 25% |
| Guild Treasury | 15% |
| Team (12mo vesting) | 10% |
| Waitlist Airdrop | 5% |
| Marketing | 5% |

---

## Repo Structure

```
gogquest/
├── frontend/          # Static HTML/CSS/JS site
│   ├── index.html     # Landing page
│   ├── quest.html     # Quest board (Phantom connect)
│   ├── docs.html      # Documentation
│   ├── hunter.html    # Hunter profile
│   ├── waitlist.js    # Waitlist Supabase integration
│   └── favicon.svg    # Brand icon
├── contracts/         # Anchor smart contracts (Solana)
│   ├── programs/
│   │   └── gogquest/
│   │       └── src/
│   │           └── lib.rs
│   ├── tests/
│   └── Anchor.toml
├── corvus/            # Corvus AI judge service
│   ├── corvus.php     # PHP evaluation endpoint
│   └── README.md
├── docs/              # Extended documentation
│   └── whitepaper.md
└── README.md
```

---

## Stack

| Layer | Technology |
|-------|-----------|
| Chain | Solana (mainnet-beta) |
| Smart contracts | Anchor 0.31 · Rust |
| Frontend | HTML/CSS/JS · GSAP · Lenis |
| Hosting | Hostinger static |
| Database | Supabase (PostgreSQL) |
| AI Judge | Claude API (Anthropic) |
| Wallet | Phantom · Solflare |

---

## Links

- **Website:** [gogquest.xyz](https://gogquest.xyz)
- **Quest Board:** [gogquest.xyz/quest.html](https://gogquest.xyz/quest.html)
- **Docs:** [gogquest.xyz/docs.html](https://gogquest.xyz/docs.html)
- **X:** [@GOGquest](https://x.com/GOGquest)
- **Telegram:** [t.me/gogquest](https://t.me/gogquest)

---

## Roadmap

- [x] Landing page + waitlist
- [x] Quest board (post + submit)
- [x] Corvus AI judge
- [x] Hunter profiles
- [x] Admin panel
- [ ] $GOG token launch (pump.fun)
- [ ] Smart contract escrow (mainnet)
- [ ] NFT card minting
- [ ] Governance + DAO

---

## License

MIT — see [LICENSE](LICENSE)

---

*Corvus always collects.*
