//! Reader that walks a slice of concatenated varints.

use crate::{decode, encode, VarintError};

/// Cursor over a byte slice holding one or more consecutive varints.
pub struct VarintReader<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> VarintReader<'a> {
    /// Wraps a slice, starting at its first byte.
    pub fn new(bytes: &'a [u8]) -> Self {
        VarintReader { bytes, offset: 0 }
    }

    /// Number of bytes consumed so far.
    pub fn offset(&self) -> usize {
        self.offset
    }

    /// Unread tail of the underlying slice.
    pub fn remaining(&self) -> &'a [u8] {
        &self.bytes[self.offset..]
    }

    /// True when every byte has been consumed.
    pub fn is_empty(&self) -> bool {
        self.offset >= self.bytes.len()
    }

    /// Decodes the next value and advances the cursor.
    pub fn next_value(&mut self) -> Result<u64, VarintError> {
        let (value, used) = decode(self.remaining())?;
        self.offset += used;
        Ok(value)
    }

    /// Drains the slice, failing on the first malformed value.
    pub fn collect_all(&mut self) -> Result<Vec<u64>, VarintError> {
        let mut values = Vec::new();
        while !self.is_empty() {
            values.push(self.next_value()?);
        }
        Ok(values)
    }
}

/// Encodes a run of values back to back.
pub fn encode_all(values: &[u64]) -> Vec<u8> {
    let mut out = Vec::new();
    for &value in values {
        encode(value, &mut out);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_slice_yields_nothing() {
        let mut reader = VarintReader::new(&[]);
        assert!(reader.is_empty());
        assert_eq!(reader.collect_all(), Ok(Vec::new()));
    }

    #[test]
    fn sequential_values_round_trip() {
        let values = [0u64, 1, 300, 70_000, u64::MAX];
        let bytes = encode_all(&values);
        let mut reader = VarintReader::new(&bytes);
        assert_eq!(reader.collect_all(), Ok(values.to_vec()));
        assert_eq!(reader.offset(), bytes.len());
        assert!(reader.remaining().is_empty());
    }

    #[test]
    fn cursor_advances_one_value_at_a_time() {
        let bytes = encode_all(&[300, 5]);
        let mut reader = VarintReader::new(&bytes);
        assert_eq!(reader.next_value(), Ok(300));
        assert_eq!(reader.offset(), 2);
        assert_eq!(reader.remaining(), &[0x05u8][..]);
        assert_eq!(reader.next_value(), Ok(5));
    }

    #[test]
    fn malformed_tail_reports_error() {
        let mut bytes = encode_all(&[1, 2]);
        bytes.push(0x80);
        let mut reader = VarintReader::new(&bytes);
        assert_eq!(reader.collect_all(), Err(VarintError::Truncated));
    }
}
