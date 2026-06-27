# varint-codec

Unsigned LEB128 varint codec for byte streams. Values are written seven bits
per byte, least significant group first, with the high bit marking continuation.
Decoding reports truncated, overlong, and out-of-range payloads as typed errors.

```
cargo run --quiet -- encode 300
ac 02 (2 bytes)

cargo run --quiet -- decode ac02
300 (2 bytes)
```

Unit tests live beside the code in `#[cfg(test)]` modules:

```
cargo test
```
