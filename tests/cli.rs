//! The `spola` command, run as a real process.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// An empty directory for one test.
fn dir(test: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(test);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn spola(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_spola"))
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap()
}

fn files(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[test]
fn saving_a_checkpoint_touches_no_other_file() {
    let dir = dir("saving_a_checkpoint_touches_no_other_file");
    std::fs::write(dir.join("ask.sp"), "print(\"got {await ask(\"name?\")}\")").unwrap();
    std::fs::write(dir.join("deploy.tmp"), "not a checkpoint").unwrap();
    for state in ["deploy.prod", "deploy.staging"] {
        let out = spola(&dir, &["run", "ask.sp", "--state", state, "--detach"]);
        assert_eq!(out.status.code(), Some(3), "{out:?}");
    }
    assert_eq!(files(&dir), ["ask.sp", "deploy.prod", "deploy.staging", "deploy.tmp"]);
    assert_eq!(
        std::fs::read_to_string(dir.join("deploy.tmp")).unwrap(),
        "not a checkpoint"
    );

    let out = spola(&dir, &["resume", "deploy.prod", "--with", "Ada"]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "got Ada\n");
}

#[test]
fn sleep_needs_a_number() {
    let dir = dir("sleep_needs_a_number");
    for arg in ["\"5\"", "nil", "", "float(\"nan\")"] {
        std::fs::write(dir.join("sleep.sp"), format!("await sleep({arg})\nprint(\"slept\")")).unwrap();
        let out = spola(&dir, &["run", "sleep.sp"]);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(1), "sleep({arg}): {out:?}");
        assert!(stderr.contains("sleep(seconds) needs a number"), "{stderr}");
        assert!(out.stdout.is_empty(), "{out:?}");
    }
    for arg in ["0", "0.01", "-1"] {
        std::fs::write(dir.join("sleep.sp"), format!("await sleep({arg})\nprint(\"slept\")")).unwrap();
        let out = spola(&dir, &["run", "sleep.sp"]);
        assert_eq!(String::from_utf8_lossy(&out.stdout), "slept\n", "sleep({arg})");
    }
}
