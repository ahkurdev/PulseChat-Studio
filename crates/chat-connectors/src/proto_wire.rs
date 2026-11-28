//! Minimal zero-dependency protobuf wire-format decoder for TikTok Webcast frames.

#[derive(Debug, Clone, Copy)]
pub enum WireValue<'a> {
    Varint(u64),
    Bytes(&'a [u8]),
}

#[derive(Debug, Clone, Copy)]
pub struct WireField<'a> {
    pub field_number: u32,
    pub value: WireValue<'a>,
}

pub fn read_varint(buf: &[u8], pos: &mut usize) -> Option<u64> {
    let mut result = 0u64;
    let mut shift = 0u32;
    while *pos < buf.len() && shift < 64 {
        let b = buf[*pos];
        *pos += 1;
        result |= ((b & 0x7F) as u64) << shift;
        if b & 0x80 == 0 {
            return Some(result);
        }
        shift += 7;
    }
    None
}

pub fn decode_fields(buf: &[u8]) -> Vec<WireField<'_>> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    while pos < buf.len() {
        let Some(tag) = read_varint(buf, &mut pos) else {
            break;
        };
        let field_number = (tag >> 3) as u32;
        let wire_type = (tag & 0x07) as u8;
        match wire_type {
            0 => {
                let Some(v) = read_varint(buf, &mut pos) else {
                    break;
                };
                out.push(WireField {
                    field_number,
                    value: WireValue::Varint(v),
                });
            }
            1 => {
                if pos + 8 > buf.len() {
                    break;
                }
                pos += 8;
            }
            2 => {
                let Some(len) = read_varint(buf, &mut pos) else {
                    break;
                };
                let len = len as usize;
                if pos + len > buf.len() {
                    break;
                }
                let slice = &buf[pos..pos + len];
                pos += len;
                out.push(WireField {
                    field_number,
                    value: WireValue::Bytes(slice),
                });
            }
            5 => {
                if pos + 4 > buf.len() {
                    break;
                }
                pos += 4;
            }
            _ => break,
        }
    }
    out
}

pub fn encode_varint(mut v: u64, out: &mut Vec<u8>) {
    loop {
        let mut b = (v & 0x7F) as u8;
        v >>= 7;
        if v != 0 {
            b |= 0x80;
        }
        out.push(b);
        if v == 0 {
            break;
        }
    }
}

pub fn encode_bytes_field(field_number: u32, data: &[u8], out: &mut Vec<u8>) {
    encode_varint(((field_number as u64) << 3) | 2, out);
    encode_varint(data.len() as u64, out);
    out.extend_from_slice(data);
}

pub fn encode_varint_field(field_number: u32, v: u64, out: &mut Vec<u8>) {
    encode_varint((field_number as u64) << 3, out);
    encode_varint(v, out);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_wire_fields() {
        let mut buf = Vec::new();
        encode_varint_field(1, 42, &mut buf);
        encode_bytes_field(2, b"hello", &mut buf);
        let fields = decode_fields(&buf);
        assert_eq!(fields.len(), 2);
        assert!(matches!(fields[0].value, WireValue::Varint(42)));
        assert!(matches!(fields[1].value, WireValue::Bytes(b"hello")));
    }
}
