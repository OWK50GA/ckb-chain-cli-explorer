# chain-explorer-cli

A Rust CLI for exploring the [Nervos CKB](https://nervos.org) blockchain. Connects to the testnet (or mainnet) RPC and outputs JSON — pipe it into `jq` or whatever you like.

## What it does

- **`block`** — fetches the latest block and prints every transaction with its inputs and outputs, including capacities and full script details
- **`cell`** — takes a live outpoint (`tx_hash:index`) and decodes the cell: capacity, lock script, type script (if any), and data (if any)

## Requirements

- Rust (edition 2024)
- Network access to `https://testnet.ckb.dev` or `https://mainnet.ckb.dev`

## Build

```bash
cargo build --release
```

## Usage

### Fetch the latest block

```bash
cargo run -- block
```

```bash
# mainnet
cargo run -- --chain mainnet block
```

### Decode a cell by outpoint

```bash
cargo run -- cell --outpoint <tx_hash>:<index>
```

Example:

```bash
cargo run -- cell --outpoint 8dd1e095e9a623b51af7a056937e582141a6d84730d748b918d4592ba740155b:0
```

### Chain selection

The `--chain` flag defaults to `testnet`. You can also set it via the `HOOVER_CHAIN` environment variable:

```bash
HOOVER_CHAIN=mainnet cargo run -- block
```

## Output format

All output is pretty-printed JSON.

### `block`

```json
{
  "block_number": 20842415,
  "block_hash": "0x7083701e...",
  "transactions": [
    {
      "tx_hash": "0x8dd1e095...",
      "inputs": ["coinbase"],
      "outputs": [
        {
          "index": 0,
          "capacity": 56932467935,
          "lock": {
            "code_hash": "0x9bd7e06f...",
            "hash_type": "type",
            "args": "0xda648442..."
          }
        }
      ]
    }
  ]
}
```

### `cell`

```json
{
  "capacity": 56932467935,
  "lock": {
    "code_hash": "0x9bd7e06f...",
    "hash_type": "type",
    "args": "0xda648442..."
  },
  "type_": {
    "code_hash": "0x5e7a36a7...",
    "hash_type": "type",
    "args": "0x"
  },
  "data": "0x0000000100000000"
}
```

`type_` and `data` are omitted when not present.

## Pipe with jq

```bash
# get all output capacities from the latest block
cargo run -- block | jq '[.transactions[].outputs[].capacity]'

# get the lock args of a specific cell
cargo run -- cell --outpoint <tx_hash>:<index> | jq '.lock.args'
```
