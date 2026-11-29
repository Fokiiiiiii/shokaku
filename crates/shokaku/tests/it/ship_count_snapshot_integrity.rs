use shokaku::{
    login::{Region, snapshot::Snapshot},
    protocol::{encode_frame, read_frame},
    wire::{WireMessage, WireValue},
};
use std::{fs, io::Cursor};

#[test]
fn duplicate_ship_ids_are_rejected_before_counts_can_diverge() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let mut input = Cursor::new(fs::read(path).unwrap());
    let mut output = Vec::new();
    let mut changed = false;
    while let Some(mut frame) = read_frame(&mut input).unwrap() {
        if matches!(frame.packet_id, 12001 | 12010) {
            let mut list = WireMessage::parse(&frame.payload).unwrap();
            if !changed
                && let Some(ship) = list
                    .fields
                    .iter()
                    .find(|field| {
                        field.tag == 1 && matches!(field.value, WireValue::LengthDelimited(_))
                    })
                    .cloned()
            {
                list.fields.push(ship);
                changed = true;
            }
            frame.payload = list.encode();
        }
        if frame.packet_id == 11002 {
            let mut info = WireMessage::parse(&frame.payload).unwrap();
            info.set_varint(3, info.last_varint(3).unwrap() + 1);
            frame.payload = info.encode();
        }
        output.extend(encode_frame(frame.packet_id, frame.packet_index, &frame.payload).unwrap());
    }
    assert!(changed);
    let path =
        crate::support::temp_dir().join(format!("shokaku-duplicate-ships-{}", std::process::id()));
    fs::write(&path, output).unwrap();
    assert!(Snapshot::load(&path, Region::Jp, 190001).is_err());
    fs::remove_file(path).unwrap();
}
