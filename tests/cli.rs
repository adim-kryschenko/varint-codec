use std::process::Command;

fn run(args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_varint"))
        .args(args)
        .output()
        .expect("binary runs");
    assert!(output.status.success());
    String::from_utf8(output.stdout).expect("utf-8 output")
}

#[test]
fn encode_prints_hex_bytes() {
    assert_eq!(run(&["encode", "300"]).trim(), "ac 02 (2 bytes)");
}

#[test]
fn decode_prints_value() {
    assert_eq!(run(&["decode", "ac02"]).trim(), "300 (2 bytes)");
}
