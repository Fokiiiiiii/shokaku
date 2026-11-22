#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WireValue {
    Varint(u64),
    Fixed64([u8; 8]),
    LengthDelimited(Vec<u8>),
    Fixed32([u8; 4]),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WireField {
    pub tag: u32,
    pub value: WireValue,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct WireMessage {
    pub fields: Vec<WireField>,
}

fn read_varint(data: &[u8], pos: &mut usize) -> Option<u64> {
    let mut value = 0u64;
    for shift in (0..=63).step_by(7) {
        let byte = *data.get(*pos)?;
        *pos += 1;
        if shift == 63 && byte > 1 {
            return None;
        }
        value |= u64::from(byte & 127) << shift;
        if byte & 128 == 0 {
            return Some(value);
        }
    }
    None
}

fn write_varint(mut value: u64, out: &mut Vec<u8>) {
    while value >= 128 {
        out.push((value as u8) | 128);
        value >>= 7;
    }
    out.push(value as u8);
}

impl WireMessage {
    pub fn parse(data: &[u8]) -> Option<Self> {
        let mut fields = Vec::new();
        let mut pos = 0;
        while pos < data.len() {
            let key = read_varint(data, &mut pos)?;
            let tag = u32::try_from(key >> 3).ok()?;
            if tag == 0 || tag > 0x1fff_ffff {
                return None;
            }
            let value = match key & 7 {
                0 => WireValue::Varint(read_varint(data, &mut pos)?),
                1 => {
                    let end = pos.checked_add(8)?;
                    let bytes = data.get(pos..end)?.try_into().ok()?;
                    pos = end;
                    WireValue::Fixed64(bytes)
                }
                2 => {
                    let len = usize::try_from(read_varint(data, &mut pos)?).ok()?;
                    let end = pos.checked_add(len)?;
                    let bytes = data.get(pos..end)?.to_vec();
                    pos = end;
                    WireValue::LengthDelimited(bytes)
                }
                5 => {
                    let end = pos.checked_add(4)?;
                    let bytes = data.get(pos..end)?.try_into().ok()?;
                    pos = end;
                    WireValue::Fixed32(bytes)
                }
                _ => return None,
            };
            fields.push(WireField { tag, value });
        }
        Some(Self { fields })
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        for field in &self.fields {
            let wire = match field.value {
                WireValue::Varint(_) => 0,
                WireValue::Fixed64(_) => 1,
                WireValue::LengthDelimited(_) => 2,
                WireValue::Fixed32(_) => 5,
            };
            write_varint((u64::from(field.tag) << 3) | wire, &mut out);
            match &field.value {
                WireValue::Varint(v) => write_varint(*v, &mut out),
                WireValue::Fixed64(v) => out.extend_from_slice(v),
                WireValue::LengthDelimited(v) => {
                    write_varint(v.len() as u64, &mut out);
                    out.extend_from_slice(v);
                }
                WireValue::Fixed32(v) => out.extend_from_slice(v),
            }
        }
        out
    }

    pub fn varint(&self, tag: u32) -> Option<u64> {
        self.repeated(tag).find_map(WireValue::as_varint)
    }
    pub fn last_varint(&self, tag: u32) -> Option<u64> {
        self.repeated(tag).filter_map(WireValue::as_varint).last()
    }
    pub fn length_delimited(&self, tag: u32) -> Option<&[u8]> {
        self.repeated(tag).find_map(WireValue::as_bytes)
    }
    pub fn repeated(&self, tag: u32) -> impl Iterator<Item = &WireValue> {
        self.fields
            .iter()
            .filter(move |f| f.tag == tag)
            .map(|f| &f.value)
    }
    pub fn set_varint(&mut self, tag: u32, value: u64) {
        if let Some(f) = self
            .fields
            .iter_mut()
            .find(|f| f.tag == tag && matches!(f.value, WireValue::Varint(_)))
        {
            f.value = WireValue::Varint(value);
        } else {
            self.fields.push(WireField {
                tag,
                value: WireValue::Varint(value),
            });
        }
    }
    pub fn set_length_delimited(&mut self, tag: u32, value: Vec<u8>) {
        if let Some(f) = self
            .fields
            .iter_mut()
            .find(|f| f.tag == tag && matches!(f.value, WireValue::LengthDelimited(_)))
        {
            f.value = WireValue::LengthDelimited(value);
        } else {
            self.fields.push(WireField {
                tag,
                value: WireValue::LengthDelimited(value),
            });
        }
    }
    pub fn remove(&mut self, tag: u32) {
        self.fields.retain(|f| f.tag != tag);
    }
}

pub fn has_fields(payload: &[u8], tags: &[u32]) -> bool {
    let Some(message) = WireMessage::parse(payload) else {
        return false;
    };
    tags.iter()
        .all(|tag| message.fields.iter().any(|field| field.tag == *tag))
}

impl WireValue {
    pub fn as_varint(&self) -> Option<u64> {
        if let Self::Varint(value) = self {
            Some(*value)
        } else {
            None
        }
    }

    pub fn as_bytes(&self) -> Option<&[u8]> {
        if let Self::LengthDelimited(value) = self {
            Some(value)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_required_tags_and_rejects_malformed_payloads() {
        assert!(has_fields(&[8, 1, 16, 0], &[1, 2]));
        assert!(has_fields(&[8, 1, 8, 2], &[1]));
        assert!(has_fields(&[], &[]));
        assert!(!has_fields(&[8, 1], &[1, 2]));
        assert!(!has_fields(&[8, 1, 18, 2, 1], &[1]));
    }

    #[test]
    fn round_trip_order_unknown_fields_and_repetition() {
        let bytes = [
            0x18, 1, 0x0a, 2, 1, 2, 0x18, 3, 0x21, 1, 2, 3, 4, 5, 6, 7, 8,
        ];
        let parsed = WireMessage::parse(&bytes).unwrap();
        assert_eq!(parsed.encode(), bytes);
        assert_eq!(parsed.repeated(3).count(), 2);
        assert_eq!(parsed.length_delimited(1), Some(&[1, 2][..]));
    }

    #[test]
    fn updates_and_removes_fields() {
        let mut message = WireMessage::parse(&[8, 1, 8, 2, 18, 1, 9]).unwrap();
        message.set_varint(1, 7);
        message.set_varint(3, 4);
        message.set_length_delimited(2, vec![5, 6]);
        message.remove(1);
        assert_eq!(message.varint(3), Some(4));
        assert_eq!(message.length_delimited(2), Some(&[5, 6][..]));
        assert!(WireMessage::parse(&[10, 3, 1]).is_none());
        assert!(WireMessage::parse(&[11, 12]).is_none());
    }

    #[test]
    fn rejects_truncated_lengths_groups_and_zero_tags() {
        for bytes in [
            &[10, 2, 1][..],
            &[10, 5, 1, 2][..],
            &[11][..],
            &[12][..],
            &[0][..],
        ] {
            assert!(WireMessage::parse(bytes).is_none(), "{bytes:?}");
        }
    }

    #[test]
    fn replaces_first_matching_value_appends_missing_values_and_removes_all() {
        let mut message = WireMessage::parse(&[8, 1, 8, 2, 18, 1, 9, 18, 1, 8]).unwrap();
        message.set_varint(1, 7);
        message.set_varint(3, 4);
        message.set_length_delimited(2, vec![5, 6]);
        message.set_length_delimited(4, vec![7]);
        assert_eq!(
            message
                .repeated(1)
                .filter_map(WireValue::as_varint)
                .collect::<Vec<_>>(),
            [7, 2]
        );
        assert_eq!(
            message
                .repeated(2)
                .filter_map(WireValue::as_bytes)
                .collect::<Vec<_>>(),
            [&[5, 6][..], &[8][..]]
        );
        assert_eq!(
            message
                .repeated(4)
                .filter_map(WireValue::as_bytes)
                .collect::<Vec<_>>(),
            [&[7][..]]
        );
        message.remove(1);
        message.remove(2);
        assert_eq!(message.repeated(1).count(), 0);
        assert_eq!(message.repeated(2).count(), 0);
    }
}
