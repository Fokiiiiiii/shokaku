/// Encodes a game frame with a two-byte length and a five-byte header.
pub fn encode_frame(packet_id: u16, packet_index: u16, payload: &[u8]) -> Option<Vec<u8>> {
    const HEADER_BODY_LEN: u16 = 5;
    let body_len = u16::try_from(payload.len())
        .ok()?
        .checked_add(HEADER_BODY_LEN)?;
    let mut frame = Vec::with_capacity(2 + usize::from(body_len));
    frame.extend_from_slice(&body_len.to_be_bytes());
    frame.push(0);
    frame.extend_from_slice(&packet_id.to_be_bytes());
    frame.extend_from_slice(&packet_index.to_be_bytes());
    frame.extend_from_slice(payload);
    Some(frame)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_header_and_payload_bytes() {
        assert_eq!(
            encode_frame(0x1234, 0xabcd, &[0x11, 0x22]).as_deref(),
            Some(&[0, 7, 0, 0x12, 0x34, 0xab, 0xcd, 0x11, 0x22][..])
        );
        assert_eq!(encode_frame(0, 0, &[]).unwrap(), [0, 5, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn rejects_lengths_that_cannot_fit_the_wire_header() {
        let max_payload = usize::from(u16::MAX) - 5;
        let frame = encode_frame(u16::MAX, u16::MAX, &vec![0; max_payload]).unwrap();
        assert_eq!(frame.len(), usize::from(u16::MAX) + 2);
        assert_eq!(frame[..7], [0xff, 0xff, 0, 0xff, 0xff, 0xff, 0xff]);
        assert!(encode_frame(0, 0, &vec![0; max_payload + 1]).is_none());
    }
}
