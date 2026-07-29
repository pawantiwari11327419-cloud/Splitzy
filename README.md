# Splitzy

> **Split fairly. Settle instantly.**

Splitzy is a Stellar-powered bill-splitting dApp for creating shared bills,
tracking participant payments, and settling expenses transparently on Soroban.
It combines a responsive Next.js dashboard, Freighter signing, live contract
event streaming, and two communicating smart contracts.

## Features

- Create a shared bill with an owner and total amount.
- Add Stellar accounts as bill participants.
- Record each participant's remaining share on-chain.
- Settle a fully paid bill through the owner wallet.
- Optionally create a permanent receipt through inter-contract communication.
- Stream `bill_new`, `part_add`, `sharepay`, `settled`, and `recorded` events.
- Refresh selected bill state automatically every eight seconds.
- Handle missing wallets, rejected signatures, invalid amounts, and failed RPC calls.
- Work across mobile, tablet, and desktop layouts.

## Architecture

```mermaid
flowchart TD
    UI["Next.js dashboard"] --> Wallet["Freighter wallet"]
    UI --> RPC["Stellar Soroban RPC"]
    Wallet --> Bill["Split bill contract"]
    RPC --> Bill
    Bill --> Registry["Receipt registry contract"]
    RPC --> Events["Live event stream"]
    Events --> UI
```

The original methods remain available for compatibility:
`create_bill`, `add_participant`, `pay_share`, `settle_bill`, `get_bill`, and
`get_participant`. When `NEXT_PUBLIC_RECEIPT_REGISTRY_CONTRACT_ID` is configured,
the frontend calls `settle_and_record`, which settles the bill and invokes the
receipt registry in the same contract transaction.

## Project Structure

- `app/page.tsx` — responsive dashboard and transaction states.
- `app/contract.ts` — simulation, Freighter signing, submission, and confirmation.
- `app/events.ts` — Soroban event retrieval and cursor-based streaming.
- `app/wallet.ts` — Freighter access and Testnet validation.
- `soroban/src/lib.rs` — primary bill contract, events, and inter-contract call.
- `soroban/receipt-registry/src/lib.rs` — settlement receipt contract.
- `scripts/deploy-soroban.ps1` — two-contract Testnet deployment workflow.
- `.github/workflows/ci.yml` — contract compilation/tests and frontend checks.

## Local Setup

Prerequisites:

- Node.js 20 or newer
- Rust with the `wasm32v1-none` target
- Stellar CLI
- Freighter browser extension configured for Testnet

```bash
git clone https://github.com/pawantiwari11327419-cloud/Splitzy.git
cd Splitzy
npm install
```

Copy `.env.example` to `.env.local` and add deployed contract IDs:

```dotenv
NEXT_PUBLIC_SPLIT_BILL_CONTRACT_ID=YOUR_SPLIT_BILL_CONTRACT_ID
NEXT_PUBLIC_RECEIPT_REGISTRY_CONTRACT_ID=YOUR_RECEIPT_REGISTRY_CONTRACT_ID
NEXT_PUBLIC_SOROBAN_RPC_URL=https://soroban-testnet.stellar.org:443
```

Start the development server:

```bash
npm run dev
```

## Tests and Production Build

```bash
npm run contract:compile
npm run contract:test
npm run test:frontend
npm run build
```

GitHub Actions runs all four checks for every push to `main` and every pull
request.

## Deploy the Contracts

Create and fund a Stellar Testnet identity, then run in PowerShell:

```powershell
npm run contract:deploy:testnet -- -SourceAccount YOUR_STELLAR_IDENTITY
```

The script compiles and deploys the receipt registry first, deploys the bill
contract, and prints both environment variables required by the frontend.

## Production Deployment

Import this repository into Vercel, configure the three public environment
variables from `.env.example`, and deploy the `main` branch.

- Live app: [https://splitzy-lake.vercel.app](https://splitzy-lake.vercel.app)
- Split bill contract: [CC6H6NPLLM6NMXTK6YOB2BD2Z5XP6DPRN54PUTXQYSK2DTHPYSF2YR77](https://stellar.expert/explorer/testnet/contract/CC6H6NPLLM6NMXTK6YOB2BD2Z5XP6DPRN54PUTXQYSK2DTHPYSF2YR77)
- Receipt registry contract: [CBB4PXQFCNVNOPUVX346Y6MRWVHQJAVVKYRRVLOSGOY7BAAOAIDQVNAI](https://stellar.expert/explorer/testnet/contract/CBB4PXQFCNVNOPUVX346Y6MRWVHQJAVVKYRRVLOSGOY7BAAOAIDQVNAI)
- Demonstration transaction: [2313450c58d69c083cad8303ea72e3957a793e91ff3d035b3576ceb52973a8f5](https://stellar.expert/explorer/testnet/tx/2313450c58d69c083cad8303ea72e3957a793e91ff3d035b3576ceb52973a8f5)

## Previous Compatible Testnet Contract

The original bill workflow remains compatible with contract
[`CA3Q3TVF7YIUU5BCP7KLAUYBYND4TVRWAJODKCPU4LLLS4JFPYVAIGHG`](https://stellar.expert/explorer/testnet/contract/CA3Q3TVF7YIUU5BCP7KLAUYBYND4TVRWAJODKCPU4LLLS4JFPYVAIGHG).
The new inter-contract receipt flow requires deploying the updated contract pair.

## Submission Evidence

### Mobile-responsive interface

![Splitzy mobile-responsive interface](docs/screenshots/mobile-responsive.png)

### CI/CD pipeline

<img width="1877" height="833" alt="Screenshot 2026-07-29 184658" src="https://github.com/user-attachments/assets/1766de16-5c45-4895-971d-cf01fd863412" />


### Automated tests

![Splitzy frontend tests showing six passing tests](docs/screenshots/tests-passing.png)

### Successful settlement and inter-contract communication

![Successful Stellar Testnet settle-and-record transaction](docs/screenshots/successful-transaction.png)

The [demonstration transaction](https://stellar.expert/explorer/testnet/tx/2313450c58d69c083cad8303ea72e3957a793e91ff3d035b3576ceb52973a8f5)
successfully invokes settle_and_record, settles a 5,000-unit bill shared equally
between two participants, and records the settlement through the receipt-registry
contract.

- Demo video: [Watch the 1-2 minute Splitzy demonstration](https://drive.google.com/file/d/1zZP20Y-f0-Kf5ANAxg4wMnA0mkgbf4Uq/view?usp=sharing)

## Security Notes

- Contract write operations enforce owner or participant authorization.
- Payments cannot exceed the participant's assigned share.
- Bills cannot settle until the paid total reaches the bill total.
- The legacy settlement path is retained to avoid breaking an existing deployment.
- The receipt registry is an audit record, not a token escrow or payment custodian.

## Roadmap

- Custom share amounts and percentage splits
- Stablecoin transfers linked to recorded shares
- Indexed bill discovery across devices
- Receipt verification UI
- Mainnet deployment after audit and user testing

## License

Add a license before accepting outside contributions.
