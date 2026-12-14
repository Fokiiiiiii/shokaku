use crate::wire::{WireField, WireMessage, WireValue};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct Form {
    hash: u64,
    len: usize,
    parts: Vec<Part>,
}
#[derive(Clone, Serialize, Deserialize)]
enum Part {
    Reference(usize),
    Child(usize, Vec<Part>),
    Opaque(Vec<u8>),
}
fn hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325u64, |n, b| {
        (n ^ u64::from(*b)).wrapping_mul(0x100000001b3)
    })
}
fn single(f: WireField) -> Vec<u8> {
    WireMessage { fields: vec![f] }.encode()
}

impl Form {
    pub(crate) fn new(raw: &[u8], canonical: &[u8]) -> Self {
        let mut form = Self {
            hash: hash(canonical),
            len: canonical.len(),
            parts: parts(raw, canonical, 0).unwrap_or_default(),
        };
        if form.restore(canonical).as_deref() != Some(raw) {
            form.parts = vec![Part::Opaque(raw.to_vec())];
        }
        form
    }
    pub(crate) fn restore(&self, current: &[u8]) -> Option<Vec<u8>> {
        if current.len() != self.len || hash(current) != self.hash {
            return None;
        }
        apply(&self.parts, current)
    }
}
fn parts(raw: &[u8], canonical: &[u8], depth: u8) -> Option<Vec<Part>> {
    if depth > 16 {
        return None;
    }
    let base = WireMessage::parse(canonical)?;
    let mut used = vec![false; base.fields.len()];
    let mut output = Vec::new();
    for f in WireMessage::parse(raw)?.fields {
        if let Some((i, _)) = base
            .fields
            .iter()
            .enumerate()
            .find(|(i, known)| !used[*i] && **known == f)
        {
            used[i] = true;
            output.push(Part::Reference(i));
            continue;
        }
        if let Some(bytes) = f.value.as_bytes()
            && let Some((i, nested)) = base
                .fields
                .iter()
                .enumerate()
                .filter(|(i, known)| !used[*i] && known.tag == f.tag)
                .find_map(|(i, known)| Some((i, parts(bytes, known.value.as_bytes()?, depth + 1)?)))
        {
            used[i] = true;
            output.push(Part::Child(i, nested));
        } else {
            output.push(Part::Opaque(single(f)));
        }
    }
    Some(output)
}
fn apply(parts: &[Part], current: &[u8]) -> Option<Vec<u8>> {
    let fields = WireMessage::parse(current)?.fields;
    let mut output = Vec::new();
    for part in parts {
        match part {
            Part::Reference(i) => output.extend(single(fields.get(*i)?.clone())),
            Part::Child(i, nested) => {
                let f = fields.get(*i)?;
                output.extend(single(WireField {
                    tag: f.tag,
                    value: WireValue::LengthDelimited(apply(nested, f.value.as_bytes()?)?),
                }));
            }
            Part::Opaque(bytes) => output.extend(bytes),
        }
    }
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unknown_nested_fields_keep_their_order_without_replaying_an_obsolete_value() {
        let child = |extra: bool, n| {
            let mut m = WireMessage::default();
            if extra {
                m.set_varint(75, 11);
            }
            m.set_varint(1, n);
            m.encode()
        };
        let build = |extra: bool, n| {
            let mut m = WireMessage::default();
            if extra {
                m.set_varint(89, 123);
            }
            m.set_length_delimited(2, child(extra, n));
            m.set_varint(1, 9);
            m.encode()
        };
        let original = build(true, 7);
        let normalized = build(false, 7);
        let shape = Form::new(&original, &normalized);
        assert_eq!(shape.restore(&normalized), Some(original));
        assert!(shape.restore(&build(false, 8)).is_none());
    }
}
