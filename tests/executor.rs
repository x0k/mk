#![cfg(unix)]

use std::{
    fs,
    io::Read,
    io::Write,
    os::unix::process::{CommandExt, ExitStatusExt},
    path::{Path, PathBuf},
    process::{Child, Command, ExitStatus, Stdio},
    sync::atomic::{AtomicU32, Ordering},
    time::{Duration, Instant},
};

const SLEEP_SCRIPT: &str = "#!/bin/sh\n\nmain:\n    sleep 30\n";

fn test_tmpdir(name: &str) -> PathBuf {
    static COUNTER: AtomicU32 = AtomicU32::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "mk-executor-test-{}-{name}-{n}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn temp_files(tmp: &Path) -> Vec<PathBuf> {
    fs::read_dir(tmp)
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name().is_some_and(|name| {
                let name = name.to_string_lossy();
                name.starts_with("mk-") && name.ends_with(".tmp")
            })
        })
        .collect()
}

/// Spawns `mk -P executor <target>` in its own process group, feeding the
/// mkfile over stdin. With `ignore_sigint`, mk starts with SIGINT ignored,
/// as when launched from a context that ignores it.
fn spawn_mk(content: &str, target: &str, tmp: &Path, ignore_sigint: bool) -> Child {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mk"));
    command
        .arg("-P")
        .arg("executor")
        .arg(target)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env("TMPDIR", tmp)
        .process_group(0);
    if ignore_sigint {
        unsafe {
            command.pre_exec(|| {
                libc::signal(libc::SIGINT, libc::SIG_IGN);
                Ok(())
            });
        }
    }
    let mut child = command.spawn().unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(content.as_bytes())
        .unwrap();
    child
}

/// Waits until the temp script exists, plus a settle delay so the executor
/// has installed its signal dispositions and spawned the script child.
fn wait_for_temp_script(tmp: &Path) {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if !temp_files(tmp).is_empty() {
            std::thread::sleep(Duration::from_millis(200));
            return;
        }
        assert!(Instant::now() < deadline, "temp script never appeared");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn signal_group(child: &Child, sig: i32) {
    let rc = unsafe { libc::killpg(child.id() as libc::pid_t, sig) };
    assert_eq!(rc, 0, "killpg({sig}) failed");
}

fn wait_timeout(child: &mut Child, secs: u64) -> ExitStatus {
    let deadline = Instant::now() + Duration::from_secs(secs);
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            return status;
        }
        if Instant::now() >= deadline {
            signal_group(child, libc::SIGKILL);
            let _ = child.wait();
            panic!("mk did not exit within {secs}s");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn run_and_assert_clean(content: &str, target: &str) -> ExitStatus {
    let tmp = test_tmpdir(target);
    let mut child = spawn_mk(content, target, &tmp, false);
    let status = wait_timeout(&mut child, 10);
    assert!(
        temp_files(&tmp).is_empty(),
        "temp script leaked: {:?}",
        temp_files(&tmp)
    );
    let _ = fs::remove_dir_all(&tmp);
    status
}

#[test]
fn ctrl_c_reaps_child_and_removes_temp_script() {
    let tmp = test_tmpdir("ctrl-c");
    let mut child = spawn_mk(SLEEP_SCRIPT, "main", &tmp, false);
    wait_for_temp_script(&tmp);
    // Terminal Ctrl+C signals the whole foreground process group.
    signal_group(&child, libc::SIGINT);
    let status = wait_timeout(&mut child, 5);
    assert_eq!(
        status.signal(),
        Some(libc::SIGINT),
        "mk should die by SIGINT, got {status:?}"
    );
    assert!(
        temp_files(&tmp).is_empty(),
        "temp script leaked on Ctrl+C: {:?}",
        temp_files(&tmp)
    );
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn ctrl_c_works_when_sigint_inherited_ignored() {
    let tmp = test_tmpdir("ctrl-c-ignored");
    let mut child = spawn_mk(SLEEP_SCRIPT, "main", &tmp, true);
    wait_for_temp_script(&tmp);
    signal_group(&child, libc::SIGINT);
    let status = wait_timeout(&mut child, 5);
    // mk inherited SIGINT=IGN, so it cannot die by the signal; the child
    // (reset to default in pre_exec) dies promptly and mk exits 128+2.
    assert_eq!(status.code(), Some(128 + libc::SIGINT));
    assert!(
        temp_files(&tmp).is_empty(),
        "temp script leaked on Ctrl+C: {:?}",
        temp_files(&tmp)
    );
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn executor_propagates_success_and_removes_temp_script() {
    let status = run_and_assert_clean("#!/bin/sh\n\nok:\n    echo executor-ok\n", "ok");
    assert_eq!(status.code(), Some(0));
}

#[test]
fn executor_propagates_failure_code_and_removes_temp_script() {
    let status = run_and_assert_clean("#!/bin/sh\n\nfail:\n    exit 3\n", "fail");
    assert_eq!(status.code(), Some(3));
}

#[test]
fn empty_stdin_reports_no_input() {
    let tmp = test_tmpdir("empty-stdin");
    let project = tmp.join("project");
    fs::create_dir(&project).unwrap();
    fs::write(
        project.join("mkfile"),
        "#!/bin/sh\n\nok:\n    echo executor-ok\n",
    )
    .unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_mk"));
    command
        .arg("-P")
        .arg("executor")
        .arg("ok")
        .current_dir(&project)
        .env("TMPDIR", &tmp)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0);
    let mut child = command.spawn().unwrap();
    let status = wait_timeout(&mut child, 10);
    assert_eq!(status.code(), Some(1));
    let mut stderr = String::new();
    child
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut stderr)
        .unwrap();
    assert!(stderr.contains("no input"), "stderr: {stderr}");
    assert!(
        temp_files(&tmp).is_empty(),
        "temp script leaked: {:?}",
        temp_files(&tmp)
    );
    let _ = fs::remove_dir_all(&tmp);
}
