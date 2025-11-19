# Savings Pot

## Project Description
The Savings Pot contract enables users to track their savings on the Stellar blockchain. It allows addresses to add savings amounts and track their total accumulated savings. This provides a transparent way to monitor savings progress that cannot be manipulated. The contract uses minimal storage to keep costs low.

This contract is perfect for individuals, families, or groups that want to track savings goals in a transparent and verifiable way. By storing savings records on the blockchain, you create a permanent record that cannot be altered, providing accurate tracking of your savings progress. The contract is ideal for personal savings goals, group savings, emergency funds, or any scenario where you want to maintain a permanent, verifiable record of your savings.

**Key Benefits:**
- **Permanent Records**: Savings amounts are stored permanently on the blockchain
- **Transparency**: All savings transactions are publicly verifiable
- **Goal Tracking**: Monitor progress toward savings goals
- **No Manipulation**: Savings records cannot be altered or deleted
- **Cost-Effective**: Low storage costs for maintaining savings records
- **Global Access**: Track savings from anywhere

![Contract Explorer](img/contract-explorer.png)

**Contract Address:** `CBWTVNR7DO2VUVODGJR7RHRKQHIRTXTXP7OD6LSLUJI277E6I6WK6WAE`

**View on Stellar Expert:** [https://stellar.expert/explorer/testnet/contract/CBWTVNR7DO2VUVODGJR7RHRKQHIRTXTXP7OD6LSLUJI277E6I6WK6WAE](https://stellar.expert/explorer/testnet/contract/CBWTVNR7DO2VUVODGJR7RHRKQHIRTXTXP7OD6LSLUJI277E6I6WK6WAE)

## Features
- Simple getter function to retrieve savings amounts
- Simple setter function to add savings
- Basic storage model using address-to-amount mapping
- Minimal, gas-efficient logic

## Building the Contract

To build use:
```bash
stellar contract build
```

## Deploy to Testnet
Run:

```bash
stellar contract deploy \
  --wasm target/wasm32v1-none/release/project-37.wasm \
  --source-account alice \
  --network testnet \
  --alias project-37
```


