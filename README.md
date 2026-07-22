# SolarCredits

> Decentralized microgrid renewable energy credit (REC) issuance and settlement on Stellar.

## Overview
- **Problem:** Off-grid solar operators in rural India lose revenue to manual carbon brokers and months-long payment delays.
- **Solution:** Instant tokenization of solar kWh energy generation into custom asset credits with automated settlement against corporate buyer USDC on Stellar.
- **Timeline:** Built for Stellar Bootcamp / Hackathon execution.

## Stellar Features Used
- **Soroban Smart Contracts:** Secure verification and transfer logic.
- **Custom Tokens & Trustlines:** Tokenizing kWh generation.
- **Stellar Built-in DEX:** On-chain liquidity and micro-settlements.

## Vision & Purpose
SolarCredits aims to democratize climate finance for underserved rural energy producers, unlocking liquidity and enabling microgrid expansion across emerging markets.

## Prerequisites
- **Rust:** `rustup target add wasm32-unknown-unknown`
- **Soroban CLI:** `v20.0.0` or higher

## Developer Commands

### 1. Build Contract
```bash
soroban contract build

✅ Transaction submitted successfully!
🔗 https://stellar.expert/explorer/testnet/tx/271dc775027f2ed0482f7d65eae617bb27434e32aa5838bb8366a622f7f99220
🔗 https://lab.stellar.org/r/testnet/contract/CDTG7Z2V2YL5CQ7MEJVSFPCLJZZPYWSXTP7QXZNXWBIVULC2RZRFJAP4
✅ Deployed!
CDTG7Z2V2YL5CQ7MEJVSFPCLJZZPYWSXTP7QXZNXWBIVULC2RZRFJAP4