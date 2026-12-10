//! RFC 2132 options in their `name=value` line form: the ten names a
//! Stream reads and writes, and the shape each value renders in — a type
//! name, dotted addresses, seconds, text or `0x` hex.

use std::fmt::NumBuffer;
use std::net::Ipv4Addr;

use codec::hex;
use transport::error::{Result, protocol_error};

use crate::message::{
    MessageType, OPTION_CLIENT_ID, OPTION_DNS, OPTION_HOSTNAME, OPTION_LEASE_TIME,
    OPTION_MESSAGE_TYPE, OPTION_PARAMETER_LIST, OPTION_REQUESTED_ADDRESS, OPTION_ROUTER,
    OPTION_SERVER, OPTION_SUBNET_MASK,
};

/// The named options, in the order a Stream writes them.
const NAMES: [(u8, &str); 10] = [
    (OPTION_MESSAGE_TYPE, "message-type"),
    (OPTION_SERVER, "server"),
    (OPTION_REQUESTED_ADDRESS, "requested-address"),
    (OPTION_LEASE_TIME, "lease-time"),
    (OPTION_SUBNET_MASK, "subnet-mask"),
    (OPTION_ROUTER, "router"),
    (OPTION_DNS, "dns"),
    (OPTION_HOSTNAME, "hostname"),
    (OPTION_CLIENT_ID, "client-id"),
    (OPTION_PARAMETER_LIST, "parameter-list"),
];

/// Write option `code`'s name onto `out`: its own, or `option-N`.
pub(crate) fn write_option_name(out: &mut String, code: u8) {
    if let Some((_, name)) = NAMES.iter().find(|(c, _)| *c == code) {
        out.push_str(name);
    } else {
        out.extend(["option-", code.format_into(&mut NumBuffer::new())]);
    }
}

pub(crate) fn option_code(name: &str) -> Option<u8> {
    NAMES
        .iter()
        .find(|(_, n)| *n == name)
        .map(|(c, _)| *c)
        .or_else(|| name.strip_prefix("option-")?.parse().ok())
}

/// Write a value onto `out` as its option's shape writes it: a type name,
/// addresses dotted and comma-separated, a time in seconds, text, or `0x`
/// hex. A hostname that is not UTF-8 text a line can hold is `0x` hex,
/// never a lossy guess.
pub(crate) fn write_option(out: &mut String, code: u8, value: &[u8]) {
    match code {
        OPTION_MESSAGE_TYPE => match value.first().and_then(|c| MessageType::from_code(*c)) {
            Some(kind) => out.push_str(kind.name()),
            None => out.push_str(&hex::encode(value)),
        },
        OPTION_SUBNET_MASK
        | OPTION_ROUTER
        | OPTION_DNS
        | OPTION_REQUESTED_ADDRESS
        | OPTION_SERVER
            if value.len().is_multiple_of(4) && !value.is_empty() =>
        {
            let (addresses, _) = value.as_chunks::<4>();
            let mut digits = NumBuffer::new();
            for (at, octets) in addresses.iter().enumerate() {
                if at > 0 {
                    out.push(',');
                }
                // Dotted as `Ipv4Addr` writes it, each octet in decimal.
                for (place, octet) in octets.iter().enumerate() {
                    if place > 0 {
                        out.push('.');
                    }
                    out.push_str(octet.format_into(&mut digits));
                }
            }
        }
        OPTION_LEASE_TIME => match value.as_array::<4>() {
            Some(seconds) => {
                let seconds = u32::from_be_bytes(*seconds);
                out.push_str(seconds.format_into(&mut NumBuffer::new()));
            }
            None => write_hex(out, value),
        },
        OPTION_HOSTNAME => match str::from_utf8(value) {
            Ok(text)
                if !text.is_empty()
                    && !text.starts_with("0x")
                    && !text.chars().any(char::is_control) =>
            {
                out.push_str(text);
            }
            _ => write_hex(out, value),
        },
        OPTION_CLIENT_ID | OPTION_PARAMETER_LIST => out.push_str(&net::mac::notation(value)),
        _ => write_hex(out, value),
    }
}

/// Write `value` onto `out` as `0x` and its hex digits.
fn write_hex(out: &mut String, value: &[u8]) {
    out.extend(["0x", hex::encode(value).as_str()]);
}

pub(crate) fn parse_option(code: u8, text: &str) -> Result<Vec<u8>> {
    let addresses = || -> Result<Vec<u8>> {
        let mut out = Vec::new();
        for part in text.split(',') {
            let address: Ipv4Addr = part.trim().parse().map_err(|refused| {
                protocol_error(format!("not an address: {part:?}: {refused}"))
            })?;
            out.extend_from_slice(&address.octets());
        }
        Ok(out)
    };
    Ok(match code {
        OPTION_MESSAGE_TYPE => vec![
            MessageType::parse(text)
                .ok_or_else(|| protocol_error(format!("not a message type: {text:?}")))?
                as u8,
        ],
        OPTION_SUBNET_MASK
        | OPTION_ROUTER
        | OPTION_DNS
        | OPTION_REQUESTED_ADDRESS
        | OPTION_SERVER => addresses()?,
        OPTION_LEASE_TIME => text
            .parse::<u32>()
            .map_err(|refused| protocol_error(format!("not seconds: {text:?}: {refused}")))?
            .to_be_bytes()
            .to_vec(),
        OPTION_HOSTNAME => text
            .strip_prefix("0x")
            .and_then(|digits| hex::decode(digits).ok())
            .unwrap_or_else(|| text.as_bytes().to_vec()),
        OPTION_CLIENT_ID | OPTION_PARAMETER_LIST => net::mac::parse(text)
            .map_err(|refused| protocol_error(format!("not colon-separated hex: {refused}")))?,
        _ => text
            .strip_prefix("0x")
            .and_then(|digits| hex::decode(digits).ok())
            .ok_or_else(|| protocol_error(format!("option {code} takes 0x hex: {text:?}")))?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The value as its option's line writes it.
    fn rendered(code: u8, value: &[u8]) -> String {
        let mut out = String::new();
        write_option(&mut out, code, value);
        out
    }

    #[test]
    fn a_hostname_that_is_not_text_is_hex_both_ways() {
        let host = OPTION_HOSTNAME;
        assert_eq!(rendered(host, b"printer-7"), "printer-7");
        for value in [&b"\xffbox"[..], b"a\nb", b"0xbeef", b""] {
            let line = rendered(host, value);
            assert!(line.starts_with("0x"), "{line}");
            assert_eq!(parse_option(host, &line).expect("hex"), value);
        }
        assert_eq!(parse_option(host, "0xzz").expect("text"), b"0xzz");
    }
}
