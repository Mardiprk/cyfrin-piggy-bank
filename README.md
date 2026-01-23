# Piggy Bank Smart Contract

A Solana smart contract that implements a time-locked piggy bank. Users can lock SOL (Solana's native token) for a specified duration, and the funds can only be unlocked after the expiration timestamp.

## Features

- **Lock SOL**: Transfer SOL into a time-locked account with an expiration timestamp
- **Unlock SOL**: Withdraw funds after the expiration time has passed
- **PDA-based**: Uses Program Derived Addresses (PDAs) for secure account management
- **Destination validation**: Ensures funds are only unlocked to the originally specified destination

## Prerequisites

- [Rust](https://www.rust-lang.org/tools/install)
- [Solana CLI](https://docs.solana.com/cli/install-solana-cli-tools)
- [Anchor Framework](https://www.anchor-lang.com/docs/installation)
- [Node.js](https://nodejs.org/) and [Yarn](https://yarnpkg.com/)

## Installation

```bash
# Install dependencies
yarn install
```

## Build

```bash
# Build the program
anchor build
```

## Deploy

```bash
# Deploy to devnet (configured in Anchor.toml)
anchor deploy
```

## Usage

### Lock SOL

Lock SOL into the piggy bank with an expiration timestamp:

```typescript
const amount = new anchor.BN(1_000_000); // 0.001 SOL
const expiration = new anchor.BN(Math.floor(Date.now() / 1000) + 3600); // 1 hour from now

await program.methods
  .lock(amount, expiration)
  .accounts({
    payer: payer.publicKey,
    lock: lockPda,
    dst: destinationPublicKey,
    systemProgram: anchor.web3.SystemProgram.programId,
  })
  .rpc();
```

### Unlock SOL

Unlock funds after the expiration time has passed:

```typescript
await program.methods
  .unlock()
  .accounts({
    payer: payer.publicKey,
    lock: lockPda,
    dst: destinationPublicKey, // Must match the original destination
    systemProgram: anchor.web3.SystemProgram.programId,
  })
  .rpc();
```

## Program Structure

- **`lock`**: Locks SOL into a PDA with an expiration timestamp
- **`unlock`**: Unlocks and transfers SOL to the destination after expiration

### Accounts

- `LockState`: Stores the destination address and expiration timestamp
- PDA seeds: `[b"lock", payer.key().as_ref()]`

### Errors

- `InvalidAmount`: Amount must be greater than zero
- `InvalidExpiration`: Expiration must be in the future
- `LockNotExpired`: Cannot unlock before expiration time
- `MathOverflow`: Arithmetic overflow during transfer

## Testing

```bash
# Run tests
anchor test
```

## Program ID

```
Cp1VBPVKaAzUCczuyHQzi9aaSuKvXVnaTyxqfnLamsCu
```
