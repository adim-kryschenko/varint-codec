//! Unsigned LEB128 varint encoding and decoding.
//!
//! A value is split into seven bit groups, least significant group first. The
//! high bit of each byte marks continuation, so small values cost one byte and
//! a `u64` never needs more than ten.
//!
//! The command line front end lives in `src/main.rs`.

use std::error::Error;
use std::fmt;

mod stream;

pub use stream::{encode_all, VarintReader};

/// Largest number of bytes a `u64` varint may occupy.
pub const MAX_VARINT_LEN: usize = 10;

/// Reasons the decoder refuses a byte sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VarintError {
    /// The input ended while the continuation bit was still set.
    Truncated,
    /// More than [`MAX_VARINT_LEN`] bytes were consumed.
    Overlong,
    /// The payload set bits beyond the 64th position.
    OutOfRange,
}

impl fmt::Display for VarintError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            VarintError::Truncated => "truncated varint",
            VarintError::Overlong => "varint longer than ten bytes",
            VarintError::OutOfRange => "varint payload exceeds u64",
        };
        f.write_str(text)
    }
}

impl Error for VarintError {}

/// Appends the varint encoding of `value` to `out`.
pub fn encode(value: u64, out: &mut Vec<u8>) {
    let mut rest = value;
    loop {
        let group = (rest & 0x7f) as u8;
        rest >>= 7;
        if rest == 0 {
            out.push(group);
            return;
        }
        out.push(group | 0x80);
    }
}

/// Returns the varint encoding of `value` as a fresh buffer.
pub fn encode_to_vec(value: u64) -> Vec<u8> {
    let mut out = Vec::with_capacity(MAX_VARINT_LEN);
    encode(value, &mut out);
    out
}

/// Decodes one varint, returning the value and the number of bytes consumed.
pub fn decode(input: &[u8]) -> Result<(u64, usize), VarintError> {
    let mut value = 0u64;
    let mut shift = 0u32;
    for (index, &byte) in input.iter().enumerate() {
        if index >= MAX_VARINT_LEN {
            return Err(VarintError::Overlong);
        }
        let group = u64::from(byte & 0x7f);
        if shift == 63 && group > 1 {
            return Err(VarintError::OutOfRange);
        }
        value |= group << shift;
        if byte & 0x80 == 0 {
            return Ok((value, index + 1));
        }
        shift += 7;
        if index + 1 == MAX_VARINT_LEN {
            return Err(VarintError::Overlong);
        }
    }
    Err(VarintError::Truncated)
}

/// Byte length the encoding of `value` will occupy.
pub fn encoded_len(value: u64) -> usize {
    let mut len = 1;
    let mut rest = value >> 7;
    while rest != 0 {
        len += 1;
        rest >>= 7;
    }
    len
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_byte_range() {
        for value in 0..128u64 {
            let bytes = encode_to_vec(value);
            assert_eq!(bytes.len(), 1);
            assert_eq!(decode(&bytes), Ok((value, 1)));
        }
    }

    #[test]
    fn known_vectors() {
        assert_eq!(encode_to_vec(300), vec![0xac, 0x02]);
        assert_eq!(encode_to_vec(624_485), vec![0xe5, 0x8e, 0x26]);
        assert_eq!(decode(&[0xac, 0x02]), Ok((300, 2)));
    }

    #[test]
    fn boundary_values_round_trip() {
        let samples = [0, 127, 128, 16_383, 16_384, u32::MAX as u64, u64::MAX];
        for value in samples {
            let bytes = encode_to_vec(value);
            assert_eq!(bytes.len(), encoded_len(value));
            assert_eq!(decode(&bytes), Ok((value, bytes.len())));
        }
    }

    #[test]
    fn truncated_input_is_rejected() {
        assert_eq!(decode(&[0x80]), Err(VarintError::Truncated));
        assert_eq!(decode(&[]), Err(VarintError::Truncated));
    }

    #[test]
    fn overlong_input_is_rejected() {
        assert_eq!(decode(&[0x80u8; 11]), Err(VarintError::Overlong));
    }

    #[test]
    fn out_of_range_payload_is_rejected() {
        let mut bytes = vec![0xffu8; 9];
        bytes.push(0x02);
        assert_eq!(decode(&bytes), Err(VarintError::OutOfRange));
    }

    #[test]
    fn decode_stops_after_first_value() {
        let mut bytes = encode_to_vec(7);
        bytes.extend_from_slice(&encode_to_vec(9));
        assert_eq!(decode(&bytes), Ok((7, 1)));
    }
}
