use std::{
    fs,
    io::{self, BufRead, BufReader},
    net::SocketAddr,
    path::{Path, PathBuf},
    process::Child,
    thread,
};

#[allow(dead_code)]
pub fn fresh_dir(path: &Path) -> io::Result<PathBuf> {
    let mut candidate = path.to_path_buf();
    let mut suffix = 0;
    loop {
        match fs::create_dir(&candidate) {
            Ok(()) => return Ok(candidate),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                suffix += 1;
                let mut next = path.as_os_str().to_os_string();
                next.push(format!("-{suffix}"));
                candidate = next.into();
            }
            Err(error) => return Err(error),
        }
    }
}

pub fn listening_address(child: &mut Child) -> SocketAddr {
    let mut stderr = BufReader::new(child.stderr.take().unwrap());
    let mut line = String::new();
    loop {
        line.clear();
        assert_ne!(
            stderr.read_line(&mut line).unwrap(),
            0,
            "server exited before listening"
        );
        if let Some(address) = line.trim().strip_prefix("listening on ") {
            let address = address.parse().unwrap();
            thread::spawn(move || {
                let _ = std::io::copy(&mut stderr, &mut std::io::sink());
            });
            return address;
        }
    }
}
