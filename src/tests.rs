use crate::decode::decode_static;

fn types(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

fn left_word(hex: &str) -> String {
    format!("{:0>64}", hex)
}

fn right_word(hex: &str) -> String {
    let mut output = hex.to_string();
    output.push_str(&"0".repeat(64 - hex.len()));
    output
}

#[test]
fn decodes_uint_and_address() {
    let data = format!(
        "{}{}",
        left_word("2a"),
        left_word("1234567890abcdef1234567890abcdef12345678")
    );
    let values = decode_static(&types(&["uint256", "address"]), &data).unwrap();
    assert_eq!(values[0].value, "42");
    assert_eq!(values[1].value, "0x1234567890abcdef1234567890abcdef12345678");
}

#[test]
fn decodes_bool_and_fixed_bytes() {
    let data = format!("{}{}", left_word("01"), right_word("deadbeef"));
    let values = decode_static(&types(&["bool", "bytes4"]), &data).unwrap();
    assert_eq!(values[0].value, "true");
    assert_eq!(values[1].value, "0xdeadbeef");
}

#[test]
fn decodes_negative_int8() {
    let data = "ff".repeat(32);
    let values = decode_static(&types(&["int8"]), &data).unwrap();
    assert_eq!(values[0].value, "-1");
}

#[test]
fn decodes_sign_extended_positive_int8() {
    let mut data = "00".repeat(31);
    data.push_str("7f");
    let values = decode_static(&types(&["int8"]), &data).unwrap();
    assert_eq!(values[0].value, "127");
}

#[test]
fn rejects_short_payload() {
    assert!(decode_static(&types(&["uint256"]), "00").is_err());
}

#[test]
fn rejects_dynamic_type() {
    assert!(decode_static(&types(&["bytes"]), &left_word("00")).is_err());
}

#[test]
fn rejects_bad_uint_padding() {
    assert!(decode_static(&types(&["uint8"]), &left_word("0100")).is_err());
}
