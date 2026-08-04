# abidec

Static ABI return data is simple to inspect when every value occupies one 32-byte word. This tool decodes those words into readable values without an RPC client or a big integer dependency.

## What it does

- Accepts comma-separated static types: `uint<M>`, `int<M>`, `address`, `bool`, and `bytes<M>`.
- Requires the payload length to equal `32 * type_count`.
- Rejects non-zero padding instead of truncating a value.
- Prints one indexed line per decoded word.

## Usage

```sh
cargo run -- uint256,address 0x000000000000000000000000000000000000000000000000000000000000002a0000000000000000000000001234567890abcdef1234567890abcdef12345678
```

```text
0: uint256 = 42
1: address = 0x1234567890abcdef1234567890abcdef12345678
```

## Supported static types

- `uint8` through `uint256` in 8-bit steps.
- `int8` through `int256` in 8-bit steps; sign extension is checked.
- `bytes1` through `bytes32`; fixed bytes are right-padded in the word.
- `address` and `bool`.
- Dynamic types such as `bytes`, `string`, and arrays are intentionally rejected.

## Caveats

- Only static return data is supported.
- Hex may be passed with or without a `0x` prefix.
- Output is plain text, not JSON.
- A malformed word fails the whole decode rather than producing partial output.

## Tests

```sh
cargo test
```
