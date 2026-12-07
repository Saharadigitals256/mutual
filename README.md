# Mutual

A community health fund, run by its members. Everyone pools a little USDC each month, and when someone faces a medical bill, the group votes — majority wins, and the money is released to the person who needs it.

## About

Mutual is a community health fund on Stellar, built around a simple idea: a group of people who look after each other instead of each paying an insurer. Members contribute to a shared pool every month; when a member has a medical bill, they file a claim, the group votes on it, and once a majority approves, the claim is paid from the pool. The site shows how that works with a live pool dashboard — an example pool with members, open claims and vote counts — plus a claim form and approve/decline voting so you can watch a claim reach majority. The contract behind the pattern is the `mutual-health-pool`: the admin enrols members, members contribute, claims are filed and voted on (one vote per member per claim), and a majority yes-vote unlocks the payout. The contract is in this repo as source code; it has not been deployed, so there is no contract address yet. Mutual is a community fund, not insurance.

<img src="frontend/assets/logo.svg" alt="Mutual logo" width="200">

Built by Mutual.

## What it does

- Pool dashboard: member count, monthly contribution per member, pool balance in USDC, and a list of open claims — each with member name, amount requested, reason, votes for/against, and status — plus a full members list (first names, join month, contribution)
- Claim flow with voting: a form to submit a claim (name, amount in USDC, reason, supporting note) that adds the claim to the dashboard's open-claims list, and Approve / Decline buttons on each open claim that update vote counts live
- Majority rule: when a claim's approvals pass a majority of members, it is marked "Approved — ready to pay"
- Four-step how-it-works walkthrough, with inline SVG icons
- Real USDC and XLM Stellar Asset Contract addresses (testnet and mainnet), each linked to Stellar Expert for verification — the pool contract itself has no address yet because it is not deployed
- FAQ covering who decides a claim, what happens if the pool runs out, fake claims, leaving the pool, and whether Mutual is insurance

The dashboard and claim flow are a demo: the pool, members, claims and votes are illustrative examples, votes and claims on this page are not recorded on-chain, and no funds move.

## Layout

- `frontend/` — the website: `index.html`, `css/style.css`, `js/main.js`, `assets/logo.svg`
- `contracts/` — the Soroban health-pool contract (`mutual-health-pool`, soroban-sdk 30.0.0)
- `.env.example` — public config template; copy it to `.env` and never commit the real one
- `README.md` — this file

## Deploy

The site is static, with no build step and no server, and the publishable files are all in `frontend/`:

- **GitHub Pages:** the branch picker only offers the repo root or `/docs`, so use the Static HTML workflow instead — Pages → Build and deployment → GitHub Actions → Static HTML — and set the workflow's upload path to `frontend/`. The site then lives at `https://silver257-web.github.io/mutual/`.
- **Vercel:** import the repo at [vercel.com/new](https://vercel.com/new) and set the Root Directory to `frontend/`. No framework preset or build command needed.
- **Netlify:** set the Publish directory to `frontend/`, or drag the `frontend/` folder onto [app.netlify.com/drop](https://app.netlify.com/drop).

## Run it locally

```bash
git clone https://github.com/silver257-web/mutual.git
cd mutual/frontend
python3 -m http.server 8000
```

Then open http://localhost:8000 in your browser.

## Contracts (Rust)

A Soroban smart contract for the health pool lives in `contracts/` (crate `mutual-health-pool`, soroban-sdk 30.0.0). It implements the pool the site describes: `init` records the admin and the pool token; the admin enrols members with `add_member`; members pay in with `contribute` (a real token transfer into the pool); members file claims with `file_claim` (amount capped at the current pool balance); members vote Approve/Decline with `vote` (one vote per member per claim, yes- and no-votes both counted); and once yes-votes are a majority of enrolled members, anyone can call `payout` to transfer the claim amount to the claimant in the pool token. Views: `members`, `member_count`, `contributed`, `pool_balance`, `claim`, `claim_count`.

Test it:

```bash
cd contracts && cargo test
stellar contract build    # WASM build (wasm32v1-none)
```

The contract is included as source only and is NOT yet deployed — no contract address is claimed anywhere in this repo.

## Environment

```bash
cp .env.example .env
```

Then fill in the values in `.env` (network, Horizon and Soroban RPC URLs, and `CONTRACT_ID` after deploying). `.env` is gitignored and must never be committed.

## Part of the Stellar Soroban set

- Soroban Playground
- Soroban Starter Studio
- Stellar App Directory
- Stellar Payments Demo
- Heirloom
- Stub
- Stronghold
- Raincover
- Encore
- Mutual (this repo)
