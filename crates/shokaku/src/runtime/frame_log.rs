use serde::Serialize;
use shokaku::protocol::Frame;
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

/// The log moves to a `.1` file at this size, and the older `.1` file goes.
const MAX_BYTES: u64 = 64 * 1024 * 1024;

/// Registration and login packets, which hold passwords, tokens and tickets.
const SECRET_PACKETS: [u16; 6] = [10_001, 10_002, 10_020, 10_021, 10_022, 10_023];

#[derive(Serialize)]
struct Record<'a> {
    dir: &'a str,
    peer: String,
    packet_id: u16,
    packet_index: u16,
    payload_hex: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    redacted_bytes: Option<usize>,
}

struct Output {
    file: Option<File>,
    size: u64,
}

pub(crate) struct FrameLog {
    path: PathBuf,
    max_bytes: u64,
    output: Mutex<Output>,
    warned: Mutex<bool>,
}

fn append(path: &Path) -> io::Result<Output> {
    let file = OpenOptions::new().create(true).append(true).open(path)?;
    let size = file.metadata()?.len();
    Ok(Output {
        file: Some(file),
        size,
    })
}

fn rotated(path: &Path) -> PathBuf {
    let mut name = OsString::from(path);
    name.push(".1");
    name.into()
}

impl FrameLog {
    pub(crate) fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        Self::with_limit(path, MAX_BYTES)
    }

    fn with_limit(path: impl AsRef<Path>, max_bytes: u64) -> io::Result<Self> {
        let path = path.as_ref().to_path_buf();
        Ok(Self {
            output: Mutex::new(append(&path)?),
            path,
            max_bytes,
            warned: Mutex::new(false),
        })
    }

    fn write(&self, line: &[u8]) -> io::Result<()> {
        let mut output = self.output.lock().unwrap_or_else(PoisonError::into_inner);
        let length = line.len() as u64;
        if output.size > 0 && output.size.saturating_add(length) > self.max_bytes {
            // Windows cannot rename a file that is still open.
            output.file = None;
            let old = rotated(&self.path);
            let _ = fs::remove_file(&old);
            if fs::rename(&self.path, &old).is_err() {
                File::create(&self.path)?;
            }
        }
        if output.file.is_none() {
            *output = append(&self.path)?;
        }
        if let Some(file) = &mut output.file {
            file.write_all(line)?;
            output.size += length;
        }
        Ok(())
    }

    pub(crate) fn record(&self, dir: &str, peer: SocketAddr, frame: &Frame) {
        let secret = SECRET_PACKETS.contains(&frame.packet_id);
        let payload: &[u8] = if secret { &[] } else { &frame.payload };
        let record = Record {
            dir,
            peer: peer.to_string(),
            packet_id: frame.packet_id,
            packet_index: frame.packet_index,
            payload_hex: payload.iter().map(|byte| format!("{byte:02x}")).collect(),
            redacted_bytes: secret.then_some(frame.payload.len()),
        };
        let result = serde_json::to_vec(&record)
            .map_err(io::Error::other)
            .and_then(|mut line| {
                line.push(b'\n');
                self.write(&line)
            });
        if let Err(error) = result {
            let mut warned = self.warned.lock().unwrap_or_else(PoisonError::into_inner);
            if !*warned {
                eprintln!("frame log write failed: {error}");
                *warned = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{FrameLog, rotated};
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

    fn temporary(name: &str) -> std::path::PathBuf {
        let path =
            std::env::temp_dir().join(format!("shokaku-frame-log-{name}-{}", std::process::id()));
        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(rotated(&path));
        path
    }

    fn frame(packet_id: u16) -> Frame {
        Frame {
            marker: 0,
            packet_id,
            packet_index: 0,
            payload: b"secret-token".to_vec(),
        }
    }

    #[test]
    fn login_packets_are_logged_without_their_contents() {
        let path = temporary("secret");
        let log = FrameLog::open(&path).unwrap();
        for id in [10_020, 10_022, 11_001] {
            log.record("in", "127.0.0.1:42".parse().unwrap(), &frame(id));
        }
        drop(log);
        let contents = fs::read_to_string(&path).unwrap();
        fs::remove_file(&path).unwrap();
        let rows: Vec<serde_json::Value> = contents
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        for row in &rows[..2] {
            assert_eq!(row["payload_hex"], "");
            assert_eq!(row["redacted_bytes"], 12);
        }
        assert_eq!(rows[2]["payload_hex"], "7365637265742d746f6b656e");
        assert!(rows[2].get("redacted_bytes").is_none());
    }

    #[test]
    fn the_log_keeps_one_older_file_and_stays_under_its_limit() {
        let path = temporary("limit");
        let log = FrameLog::with_limit(&path, 1_000).unwrap();
        for _ in 0..100 {
            log.record("in", "127.0.0.1:42".parse().unwrap(), &frame(12_034));
        }
        drop(log);
        let old = rotated(&path);
        for file in [&path, &old] {
            let size = fs::metadata(file).unwrap().len();
            assert!(size > 0 && size <= 1_000, "{size}");
            fs::remove_file(file).unwrap();
        }
    }
}
