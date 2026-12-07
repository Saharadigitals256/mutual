# Mutual

A community health fund on the Stellar blockchain: members pool USDC every month, and when someone faces a medical bill, the group votes to release the money — with the pool, the claims, and every vote visible on-chain.

## About

This repo is the Mutual website — a warm, plain-language home for a community health fund on Stellar. It explains the pool pattern (monthly contributions into a pool contract, claims filed by members, majority votes, and release of funds), and includes a working pool dashboard with an illustrative example pool, a claim form, and live voting that shows how a claim reaches majority approval.

<img src="assets/logo.svg" alt="Mutual logo" width="200">

Built by Mutual.

## What it does

- Interactive pool dashboard: member count, monthly contribution per member, pool balance in USDC, and a list of open claims — each with member name, amount requested, reason, votes for/against, and status — plus a full members list (first names, join month, contribution)
- Claim flow with voting: a form to submit a claim (name, amount in USDC, reason, supporting note) that adds the claim to the dashboard's open-claims list, and Approve / Decline buttons on each open claim that update vote counts live
- Majority rule: when a claim's approvals pass a majority of members, it is marked "Approved — ready to pay"
- How-it-works walkthrough in four steps, with inline SVG icons
- Real Stellar Asset Contract addresses for USDC and XLM (testnet and mainnet), each linked to Stellar Expert for verification — the pool contract itself is presented as a mechanism only, with no invented address
- FAQ covering who decides a claim, what happens if the pool runs out, fake claims, leaving the pool, and whether Mutual is insurance

The dashboard and claim flow are a demo: the pool, members, claims and votes are illustrative examples, votes and claims on this page are not recorded on-chain, and no funds move.

## Deploy

This site is a multi-file static site — no build step, no server.

### GitHub Pages (free)

1. On GitHub, open this repo → **Settings** → **Pages**.
2. Under **Build and deployment**, set **Source** to **Deploy from a branch**.
3. Choose branch **main** and folder **/ (root)**, then **Save**.
4. After a minute or two, the site is live at `https://silver257-web.github.io/stellar-health-fund/`.

### Vercel (free)

Import this repo at [vercel.com/new](https://vercel.com/new) — no framework preset or build command needed. Vercel gives it a live URL automatically.

### Netlify (free)

Drag the repo folder onto [app.netlify.com/drop](https://app.netlify.com/drop), or import the repo — no build command needed.

## Run it locally

```bash
git clone https://github.com/silver257-web/stellar-health-fund.git
cd stellar-health-fund
python3 -m http.server 8000
```

Then open http://localhost:8000 in your browser.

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
