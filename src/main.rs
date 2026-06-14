//! Command line front end for the varint codec.

use std::io::{self, Read};
use std::process::ExitCode;

use varint_codec::{decode, encode_to_vec, encoded_len, VarintError, VarintReader};

const USAGE: &str = "\
usage: varint <command> [args]

commands:
  encode <u64>      print the varint bytes as hex
  decode <hex>      decode one varint from hex bytes
  batch             decode every line of hex bytes from stdin
  help              show this text";

enum Failure {
    Usage(String),
    Codec(VarintError),
}

impl From<VarintError> for Failure {
    fn from(err: VarintError) -> Self {
        Failure::Codec(err)
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(Failure::Usage(message)) => {
            eprintln!("error: {message}");
            eprintln!("{USAGE}");
            ExitCode::from(1)
        }
        Err(Failure::Codec(err)) => {
            eprintln!("decode error: {err}");
            ExitCode::from(2)
        }
    }
}

fn run(args: &[String]) -> Result<(), Failure> {
    let (command, rest) = args
        .split_first()
        .ok_or_else(|| Failure::Usage("missing command".to_string()))?;
    match command.as_str() {
        "encode" => {
            let raw = rest
                .first()
                .ok_or_else(|| Failure::Usage("encode needs a value".to_string()))?;
            let value: u64 = raw
                .parse()
                .map_err(|_| Failure::Usage(format!("not an unsigned integer: {raw}")))?;
            let bytes = encode_to_vec(value);
            println!(
                "{} ({} byte{})",
                format_hex(&bytes),
                encoded_len(value),
                plural(encoded_len(value))
            );
            Ok(())
        }
        "decode" => {
            let raw = rest
                .first()
                .ok_or_else(|| Failure::Usage("decode needs hex bytes".to_string()))?;
            let bytes = parse_hex(raw).map_err(Failure::Usage)?;
            let (value, used) = decode(&bytes)?;
            if used < bytes.len() {
                eprintln!("note: {} trailing byte(s) ignored", bytes.len() - used);
            }
            println!("{value} ({used} byte{})", plural(used));
            Ok(())
        }
        "batch" => run_batch(),
        "help" | "-h" | "--help" => {
            println!("{USAGE}");
            Ok(())
        }
        other => Err(Failure::Usage(format!("unknown command: {other}"))),
    }
}

fn run_batch() -> Result<(), Failure> {
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .map_err(|err| Failure::Usage(format!("cannot read stdin: {err}")))?;
    let mut index = 0usize;
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let bytes = parse_hex(line).map_err(Failure::Usage)?;
        let mut reader = VarintReader::new(&bytes);
        for value in reader.collect_all()? {
            println!("{index}\t{value}");
            index += 1;
        }
    }
    Ok(())
}

fn parse_hex(text: &str) -> Result<Vec<u8>, String> {
    let cleaned: String = text
        .chars()
        .filter(|ch| !ch.is_whitespace() && *ch != '_')
        .collect();
    if cleaned.len() % 2 != 0 {
        return Err(format!("hex input has odd length: {}", cleaned.len()));
    }
    let mut bytes = Vec::with_capacity(cleaned.len() / 2);
    let raw = cleaned.as_bytes();
    let mut index = 0;
    while index < raw.len() {
        let pair = std::str::from_utf8(&raw[index..index + 2])
            .map_err(|_| "hex input is not valid utf-8".to_string())?;
        let byte = u8::from_str_radix(pair, 16).map_err(|_| format!("bad hex pair: {pair}"))?;
        bytes.push(byte);
        index += 2;
    }
    Ok(bytes)
}

fn format_hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<Vec<String>>()
        .join(" ")
}

fn plural(count: usize) -> &'static str {
    if count == 1 {
        ""
    } else {
        "s"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_round_trip() {
        let bytes = parse_hex("ac 02").expect("valid hex");
        assert_eq!(bytes, vec![0xac, 0x02]);
        assert_eq!(format_hex(&bytes), "ac 02");
    }

    #[test]
    fn odd_length_hex_is_rejected() {
        assert!(parse_hex("abc").is_err());
    }

    #[test]
    fn non_hex_characters_are_rejected() {
        assert!(parse_hex("zz").is_err());
    }

    #[test]
    fn batch_lines_split_on_whitespace() {
        let bytes = parse_hex("ac_02").expect("underscores are ignored");
        assert_eq!(bytes.len(), 2);
    }
}
