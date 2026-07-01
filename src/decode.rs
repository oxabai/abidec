use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodeError(String);

impl DecodeError {
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl fmt::Display for DecodeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for DecodeError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Base {
    Uint,
    Int,
    Address,
    Bool,
    Bytes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Uint(usize),
    Int(usize),
    Address,
    Bool,
    Bytes(usize),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decoded {
    pub type_label: String,
    pub value: String,
}

pub fn decode_static(types: &[String], hex_data: &str) -> Result<Vec<Decoded>, DecodeError> {
    if types.is_empty() {
        return Err(DecodeError::new("at least one type is required"));
    }
    let data = parse_hex(hex_data)?;
    let expected = types.len() * 32;
    if data.len() != expected {
        return Err(DecodeError::new(format!(
            "expected {expected} bytes for {} types, got {}",
            types.len(),
            data.len()
        )));
    }

    let mut values = Vec::with_capacity(types.len());
    for (index, spec) in types.iter().enumerate() {
        let kind = parse_type(spec)?;
        let start = index * 32;
        let word = &data[start..start + 32];
        values.push(Decoded {
            type_label: spec.trim().to_string(),
            value: decode_word(kind, word)?,
        });
    }
    Ok(values)
}

fn parse_type(spec: &str) -> Result<Kind, DecodeError> {
    let spec = spec.trim();
    if spec.is_empty() {
        return Err(DecodeError::new("empty type name"));
    }
    let bases: HashMap<&'static str, Base> = [
        ("uint", Base::Uint),
        ("int", Base::Int),
        ("address", Base::Address),
        ("bool", Base::Bool),
        ("bytes", Base::Bytes),
    ]
    .into_iter()
    .collect();

    for (prefix, base) in bases {
        if spec == prefix || spec.starts_with(prefix) {
            let suffix = &spec[prefix.len()..];
            return match base {
                Base::Uint => Ok(Kind::Uint(parse_size(suffix, 256, 8, 256, 8, spec)?)),
                Base::Int => Ok(Kind::Int(parse_size(suffix, 256, 8, 256, 8, spec)?)),
                Base::Bytes => Ok(Kind::Bytes(parse_size(suffix, 0, 1, 32, 1, spec)?)),
                Base::Address => {
                    if suffix.is_empty() {
                        Ok(Kind::Address)
                    } else {
                        Err(DecodeError::new(format!("invalid address type: {spec}")))
                    }
                }
                Base::Bool => {
                    if suffix.is_empty() {
                        Ok(Kind::Bool)
                    } else {
                        Err(DecodeError::new(format!("invalid bool type: {spec}")))
                    }
                }
            };
        }
    }
    Err(DecodeError::new(format!("unsupported static type: {spec}")))
}

fn parse_size(
    suffix: &str,
    default: usize,
    min: usize,
    max: usize,
    step: usize,
    spec: &str,
) -> Result<usize, DecodeError> {
    let size = if suffix.is_empty() {
        default
    } else {
        suffix
            .parse::<usize>()
            .map_err(|_| DecodeError::new(format!("invalid size in type: {spec}")))?
    };
    if size < min || size > max || size % step != 0 {
        return Err(DecodeError::new(format!("size out of range in type: {spec}")));
    }
    Ok(size)
}

fn decode_word(kind: Kind, word: &[u8]) -> Result<String, DecodeError> {
    match kind {
        Kind::Uint(width) => decode_uint(word, width),
        Kind::Int(width) => decode_int(word, width),
        Kind::Address => decode_address(word),
        Kind::Bool => decode_bool(word),
        Kind::Bytes(size) => decode_bytes(word, size),
    }
}

fn decode_uint(word: &[u8], width: usize) -> Result<String, DecodeError> {
    let bytes = width / 8;
    if word[..32 - bytes].iter().any(|byte| *byte != 0) {
        return Err(DecodeError::new(format!("uint{width} value has non-zero padding")));
    }
    Ok(decimal(&word[32 - bytes..]))
}

fn decode_int(word: &[u8], width: usize) -> Result<String, DecodeError> {
    let bytes = width / 8;
    let sign = word[32 - bytes] & 0x80 != 0;
    let pad = if sign { 0xff } else { 0x00 };
    if word[..32 - bytes].iter().any(|byte| *byte != pad) {
        return Err(DecodeError::new(format!("int{width} value has invalid sign padding")));
    }
    let value = &word[32 - bytes..];
    if !sign {
        return Ok(decimal(value));
    }

    let mut magnitude = value.to_vec();
    for byte in &mut magnitude {
        *byte = !*byte;
    }
    let mut carry = 1u16;
    for byte in magnitude.iter_mut().rev() {
        let sum = *byte as u16 + carry;
        *byte = sum as u8;
        carry = sum >> 8;
    }
    Ok(format!("-{}", decimal(&magnitude)))
}

fn decode_address(word: &[u8]) -> Result<String, DecodeError> {
    if word[..12].iter().any(|byte| *byte != 0) {
        return Err(DecodeError::new("address value has non-zero padding"));
    }
    Ok(format!("0x{}", to_hex(&word[12..])))
}

fn decode_bool(word: &[u8]) -> Result<String, DecodeError> {
    if word[..31].iter().any(|byte| *byte != 0) {
        return Err(DecodeError::new("bool value has non-zero padding"));
    }
    match word[31] {
        0 => Ok("false".to_string()),
        1 => Ok("true".to_string()),
        _ => Err(DecodeError::new("bool value must be 0 or 1")),
    }
}

fn decode_bytes(word: &[u8], size: usize) -> Result<String, DecodeError> {
    if word[size..].iter().any(|byte| *byte != 0) {
        return Err(DecodeError::new(format!("bytes{size} value has non-zero padding")));
    }
    Ok(format!("0x{}", to_hex(&word[..size])))
}

fn parse_hex(input: &str) -> Result<Vec<u8>, DecodeError> {
    let trimmed = input.trim();
    let raw = trimmed
        .strip_prefix("0x")
        .or_else(|| trimmed.strip_prefix("0X"))
        .unwrap_or(trimmed);
    if raw.len() % 2 != 0 {
        return Err(DecodeError::new("hex payload must have an even number of digits"));
    }
    let bytes = raw.as_bytes();
    let mut output = Vec::with_capacity(bytes.len() / 2);
    let mut index = 0;
    while index < bytes.len() {
        let high = hex_nibble(bytes[index])?;
        let low = hex_nibble(bytes[index + 1])?;
        output.push((high << 4) | low);
        index += 2;
    }
    Ok(output)
}

fn hex_nibble(byte: u8) -> Result<u8, DecodeError> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        _ => Err(DecodeError::new("hex payload contains a non-hex character")),
    }
}

fn to_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(HEX[(byte >> 4) as usize] as char);
        output.push(HEX[(byte & 0x0f) as usize] as char);
    }
    output
}

fn decimal(bytes: &[u8]) -> String {
    let mut digits = vec![0u8];
    for byte in bytes {
        let mut carry = *byte as u32;
        for digit in digits.iter_mut() {
            let value = (*digit as u32) * 256 + carry;
            *digit = (value % 10) as u8;
            carry = value / 10;
        }
        while carry > 0 {
            digits.push((carry % 10) as u8);
            carry /= 10;
        }
    }
    while digits.len() > 1 && digits.last() == Some(&0) {
        digits.pop();
    }
    digits
        .iter()
        .rev()
        .map(|digit| char::from(b'0' + *digit))
        .collect()
}
