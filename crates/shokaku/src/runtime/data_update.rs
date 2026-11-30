use std::env;
use std::ffi::OsStr;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;
use std::process::{Command, Stdio};

const DATA_REPO: &str = "https://github.com/Fokiiiiiii/amagi-data.git";
const LUA_REPO: &str = "https://github.com/AzurLaneTools/AzurLaneLuaScripts.git";

pub(crate) fn run() {
    if env::var_os("SHOKAKU_DATA_UPDATE").is_some_and(|value| value == "0") {
        return;
    }
    if let Some(path) = env::var_os("SHOKAKU_GAMEDATA") {
        let root = Path::new(&path)
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        report("GameData", root, DATA_REPO, "SHOKAKU_DATA_REPO");
    }
    if let Some(path) = env::var_os("SHOKAKU_LUA") {
        report("Lua", Path::new(&path), LUA_REPO, "SHOKAKU_LUA_REPO");
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Update {
    Current,
    Changed {
        before: Option<String>,
        after: String,
    },
    Unmanaged,
}

fn report(name: &str, path: &Path, default_repo: &str, repo_var: &str) {
    let override_repo = env::var_os(repo_var);
    let summary = match update(path, OsStr::new(default_repo), override_repo.as_deref()) {
        Ok(Update::Current) => "最新".into(),
        Ok(Update::Changed { before, after }) => {
            format!(
                "更新した ({} → {after})",
                before.as_deref().unwrap_or("なし")
            )
        }
        Ok(Update::Unmanaged) => "固定データ (更新対象外)".into(),
        Err(error) => format!("警告: 更新できなかった: {error}"),
    };
    eprintln!("data-update: {name}: {summary}");
}

fn update(path: &Path, default_repo: &OsStr, override_repo: Option<&OsStr>) -> io::Result<Update> {
    if path.join(".git").try_exists()? {
        let before = revision(path)?;
        let mut pull = git();
        pull.current_dir(path).args(["pull", "--ff-only"]);
        if let Some(repo) = override_repo {
            pull.arg("--").arg(repo).arg("HEAD");
        }
        run_git(&mut pull)?;
        let after = revision(path)?;
        return Ok(if before == after {
            Update::Current
        } else {
            Update::Changed {
                before: Some(before),
                after,
            }
        });
    }

    match fs::read_dir(path) {
        Ok(mut items) => {
            if items.next().transpose()?.is_some() {
                return Ok(Update::Unmanaged);
            }
        }
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    run_git(
        git()
            .args(["clone", "--depth", "1", "--"])
            .arg(override_repo.unwrap_or(default_repo))
            .arg(path),
    )?;
    Ok(Update::Changed {
        before: None,
        after: revision(path)?,
    })
}

fn git() -> Command {
    let mut command = Command::new("git");
    command
        .args([
            "-c",
            "http.lowSpeedLimit=1000",
            "-c",
            "http.lowSpeedTime=30",
        ])
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GCM_INTERACTIVE", "Never")
        .stdin(Stdio::null());
    command
}

fn revision(path: &Path) -> io::Result<String> {
    run_git(git().current_dir(path).args(["rev-parse", "HEAD"]))
}

fn run_git(command: &mut Command) -> io::Result<String> {
    let output = command.output()?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let detail = stderr.split_whitespace().collect::<Vec<_>>().join(" ");
        return Err(io::Error::other(format!("git {}: {detail}", output.status)));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().into())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Scratch(std::path::PathBuf);

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn data_update_clones_pulls_and_preserves_data_on_failure() {
        let path = env::temp_dir().join(format!("shokaku-data-update-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        let root = Scratch(path);
        let origin = root.0.join("origin");
        fs::create_dir(&origin).unwrap();
        let local = |args: &[&str]| {
            run_git(
                git()
                    .current_dir(&origin)
                    .args([
                        "-c",
                        "user.name=Test",
                        "-c",
                        "user.email=test@example.invalid",
                        "-c",
                        "commit.gpgSign=false",
                    ])
                    .args(args),
            )
            .unwrap()
        };
        local(&["init", "-b", "main"]);
        fs::write(origin.join("data"), "original").unwrap();
        local(&["add", "data"]);
        local(&["commit", "-m", "initial"]);
        let old = revision(&origin).unwrap();
        let copy = root.0.join("nested").join("copy");
        let repo = origin.as_os_str();

        assert_eq!(
            update(&copy, repo, None).unwrap(),
            Update::Changed {
                before: None,
                after: old.clone()
            }
        );
        assert_eq!(update(&copy, repo, None).unwrap(), Update::Current);
        assert_eq!(update(&copy, repo, Some(repo)).unwrap(), Update::Current);
        let empty = root.0.join("empty");
        fs::create_dir(&empty).unwrap();
        assert!(matches!(
            update(&empty, repo, None),
            Ok(Update::Changed { before: None, .. })
        ));

        fs::write(origin.join("data"), "updated").unwrap();
        local(&["commit", "-am", "update"]);
        let new = revision(&origin).unwrap();
        assert_eq!(
            update(&copy, repo, None).unwrap(),
            Update::Changed {
                before: Some(old),
                after: new.clone()
            }
        );
        assert!(update(&copy, repo, Some(root.0.join("missing").as_os_str())).is_err());
        assert_eq!(revision(&copy).unwrap(), new);
        assert_eq!(fs::read_to_string(copy.join("data")).unwrap(), "updated");

        let fixed = root.0.join("fixed");
        fs::create_dir(&fixed).unwrap();
        fs::write(fixed.join("data"), "fixed").unwrap();
        assert_eq!(update(&fixed, repo, None).unwrap(), Update::Unmanaged);
        assert_eq!(fs::read_to_string(fixed.join("data")).unwrap(), "fixed");
    }
}
