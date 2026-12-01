# Resolve saved crash addresses

Resolve a stack program counter to its containing symbol and byte offset. Unmapped addresses stay visible.

## Input

Provide non-overlapping `symbol START SIZE NAME` ranges and `frame ADDRESS` records. Numeric addresses and lengths are hexadecimal with a `0x` prefix.

## Run

```sh
cargo run --locked < examples/input.txt
```

Expected stdout:

```text
0x108 actor_poll+0x8
0x120 unresolved
0x135 dispatch+0x5
```

Run the tests with `cargo test --locked`.

## Current scope

Addresses must already be rebased into the supplied symbol map. Crash dump parsing, debug line tables and async-stack reconstruction are future work.

## Input limits

Standard input is limited to 1 MiB.
