use prost::Message;

use crate::protocol::Frame;

pub(crate) fn frame(packet_id: u16, index: u16, message: &impl Message) -> Frame {
    Frame {
        marker: 0,
        packet_id,
        packet_index: index,
        payload: message.encode_to_vec(),
    }
}

pub(crate) fn payload_frame(packet_id: u16, index: u16, payload: Vec<u8>) -> Frame {
    Frame {
        marker: 0,
        packet_id,
        packet_index: index,
        payload,
    }
}

pub(crate) fn ship_record(id: u32, locked: u32, extra: u32) -> Vec<u8> {
    let mut message = crate::wire::WireMessage::default();
    message.set_varint(1, u64::from(id));
    message.set_varint(2, u64::from(extra));
    message.set_varint(8, u64::from(locked));
    message.encode()
}

pub(crate) fn decode_reply<T: Message + Default>(frame: &Frame) -> T {
    T::decode(frame.payload.as_slice()).expect("valid reply payload")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, PartialEq, Message)]
    struct TestMessage {
        #[prost(uint32, tag = "1")]
        value: u32,
    }

    #[test]
    fn helpers_build_and_decode_test_frames() {
        let request = frame(1, 2, &TestMessage { value: 3 });
        assert_eq!(decode_reply::<TestMessage>(&request).value, 3);
        assert_eq!(
            crate::wire::WireMessage::parse(&ship_record(9, 1, 7))
                .unwrap()
                .varint(1),
            Some(9)
        );
    }
}
