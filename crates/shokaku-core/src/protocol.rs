use std::io::{self, ErrorKind, Read};

const HEADER_BODY_LEN: usize = 5;

#[derive(Debug, PartialEq, Eq)]
pub struct Frame {
    pub marker: u8,
    pub packet_id: u16,
    pub packet_index: u16,
    pub payload: Vec<u8>,
}

pub fn read_frame(reader: &mut impl Read) -> io::Result<Option<Frame>> {
    let mut length = [0; 2];
    match reader.read_exact(&mut length[..1]) {
        Ok(()) => {}
        Err(err) if err.kind() == ErrorKind::UnexpectedEof => return Ok(None),
        Err(err) => return Err(err),
    }
    reader.read_exact(&mut length[1..])?;
    let body_len = usize::from(u16::from_be_bytes(length));
    let payload_len = body_len.checked_sub(HEADER_BODY_LEN).ok_or_else(|| {
        io::Error::new(
            ErrorKind::InvalidData,
            format!("invalid packet size {body_len}"),
        )
    })?;

    let mut header = [0; HEADER_BODY_LEN];
    reader.read_exact(&mut header)?;
    let mut payload = vec![0; payload_len];
    reader.read_exact(&mut payload)?;
    Ok(Some(Frame {
        marker: header[0],
        packet_id: u16::from_be_bytes([header[1], header[2]]),
        packet_index: u16::from_be_bytes([header[3], header[4]]),
        payload,
    }))
}

pub fn encode_frame(packet_id: u16, packet_index: u16, payload: &[u8]) -> Option<Vec<u8>> {
    let body_len = u16::try_from(payload.len())
        .ok()?
        .checked_add(HEADER_BODY_LEN as u16)?;
    let mut frame = Vec::with_capacity(2 + usize::from(body_len));
    frame.extend_from_slice(&body_len.to_be_bytes());
    frame.push(0);
    frame.extend_from_slice(&packet_id.to_be_bytes());
    frame.extend_from_slice(&packet_index.to_be_bytes());
    frame.extend_from_slice(payload);
    Some(frame)
}

pub fn reply(
    request: &Frame,
    response_packet_id: u16,
    message: &impl prost::Message,
) -> Option<Frame> {
    let payload = message.encode_to_vec();
    encode_frame(response_packet_id, request.packet_index, &payload)?;
    Some(Frame {
        marker: 0,
        packet_id: response_packet_id,
        packet_index: request.packet_index,
        payload,
    })
}

#[cfg(test)]
mod reply_tests {
    use super::*;
    use prost::Message;

    #[derive(Clone, PartialEq, Message)]
    struct Body {
        #[prost(bytes, tag = "1")]
        value: Vec<u8>,
    }

    #[test]
    fn carries_index_and_rejects_oversized_payload() {
        let request = Frame {
            marker: 0,
            packet_id: 1,
            packet_index: 19,
            payload: vec![],
        };
        let response = reply(&request, 2, &Body { value: vec![1] }).unwrap();
        assert_eq!((response.marker, response.packet_index), (0, 19));
        assert!(
            reply(
                &request,
                2,
                &Body {
                    value: vec![0; usize::from(u16::MAX) - 4]
                }
            )
            .is_none()
        );
    }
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
