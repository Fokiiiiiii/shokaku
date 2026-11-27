use serde::Serialize;
use shokaku::protocol::Frame;
use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Mutex;

#[derive(Serialize)]
struct Record<'a> {
    dir: &'a str,
    peer: String,
    packet_id: u16,
    packet_index: u16,
    payload_hex: String,
}

pub(crate) struct FrameLog {
    file: Mutex<File>,
    warned: Mutex<bool>,
}

impl FrameLog {
    pub(crate) fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        Ok(Self {
            file: Mutex::new(OpenOptions::new().create(true).append(true).open(path)?),
            warned: Mutex::new(false),
        })
    }

    pub(crate) fn record(&self, dir: &str, peer: SocketAddr, frame: &Frame) {
        let record = Record {
            dir,
            peer: peer.to_string(),
            packet_id: frame.packet_id,
            packet_index: frame.packet_index,
            payload_hex: frame
                .payload
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect(),
        };
        let result = (|| {
            let mut file = self.file.lock().unwrap();
            serde_json::to_writer(&mut *file, &record).map_err(io::Error::other)?;
            file.write_all(b"\n")
        })();
        if let Err(error) = result {
            let mut warned = self.warned.lock().unwrap();
            if !*warned {
                eprintln!("frame log write failed: {error}");
                *warned = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::FrameLog;
    use shokaku::protocol::Frame;
    use std::fs;
    use std::net::SocketAddr;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn writes_jsonl_records_and_ignores_write_errors() {
        let path = std::env::temp_dir().join(format!(
            "shokaku-frame-log-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let log = FrameLog::open(&path).unwrap();
        let frame = Frame {
            marker: 0,
            packet_id: 12034,
            packet_index: 7,
            payload: vec![0, 0xab, 0xff],
        };
        log.record("in", "127.0.0.1:42".parse::<SocketAddr>().unwrap(), &frame);
        let contents = fs::read_to_string(&path).unwrap();
        let value: serde_json::Value = serde_json::from_str(contents.trim()).unwrap();
        assert_eq!(value["dir"], "in");
        assert_eq!(value["peer"], "127.0.0.1:42");
        assert_eq!(value["packet_id"], 12034);
        assert_eq!(value["packet_index"], 7);
        assert_eq!(value["payload_hex"], "00abff");
        drop(log);
        fs::remove_file(path).unwrap();

        #[cfg(unix)]
        {
            let failed = FrameLog::open("/dev/full").unwrap();
            failed.record("out", "127.0.0.1:42".parse().unwrap(), &frame);
        }
    }
}
