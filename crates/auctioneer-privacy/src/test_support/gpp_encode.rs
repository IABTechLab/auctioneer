//! Shared specification-derived GPP fixture encoder for privacy unit tests.
//! This is neither a section codec nor the production/reference envelope writer.

fn fibonacci(mut value: u64) -> String {
    assert!(value > 0);
    let mut weights = vec![1_u64, 2];
    while *weights.last().unwrap() <= value {
        let len = weights.len();
        weights.push(
            weights[len.checked_sub(1).unwrap()]
                .checked_add(weights[len.checked_sub(2).unwrap()])
                .unwrap(),
        );
    }
    weights.pop();
    let mut bits = vec![b'0'; weights.len()];
    for (index, weight) in weights.iter().enumerate().rev() {
        if *weight <= value {
            bits[index] = b'1';
            value = value.checked_sub(*weight).unwrap();
        }
    }
    bits.push(b'1');
    String::from_utf8(bits).unwrap()
}

pub(crate) fn encode(bits: &str) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    bits.as_bytes()
        .chunks(6)
        .map(|chunk| {
            let value = chunk
                .iter()
                .fold(0_u8, |value, bit| (value << 1_u32) | u8::from(*bit == b'1'));
            char::from(ALPHABET[usize::from(value << 6_usize.checked_sub(chunk.len()).unwrap())])
        })
        .collect()
}

/// Encode the existing fixture header from ordered inclusive section-ID ranges.
pub(crate) fn header(entries: &[(u64, u64)]) -> String {
    let mut bits = format!("000011000001{:012b}", entries.len());
    let mut previous = 0;
    for &(start, end) in entries {
        bits.push(if start == end { '0' } else { '1' });
        bits.push_str(&fibonacci(start.checked_sub(previous).unwrap()));
        if start != end {
            bits.push_str(&fibonacci(end.checked_sub(start).unwrap()));
        }
        previous = end;
    }
    encode(&bits)
}
