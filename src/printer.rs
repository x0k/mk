use std::{
    env,
    error::Error,
    ffi::OsStr,
    io::Write,
    os::unix::{
        fs::PermissionsExt,
        process::{CommandExt, ExitStatusExt},
    },
    path::{Path, PathBuf},
    process::Command,
};

use clap::ValueEnum;
use rand::{RngExt, distr::Alphanumeric};

use crate::graph;
use crate::node::Node;
use crate::segments_scanner::SegmentsScanner;

#[derive(Clone, ValueEnum, PartialEq)]
pub enum Printer {
    Stdout,
    Executor,
    Targets,
    DesugarDebug,
}

fn target_not_found(target: &str) -> Box<dyn Error> {
    format!("target not found: {}", target).into()
}

/// Removes the temp script file on drop, including on error returns and
/// panics. (The executor ignores SIGINT/SIGQUIT while waiting so this also
/// runs when the user interrupts with Ctrl+C.)
struct TempScript {
    path: PathBuf,
}

impl Drop for TempScript {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temp_script_removes_file_on_drop() {
        let path = env::temp_dir().join(format!("mk-test-{}.tmp", std::process::id()));
        std::fs::write(&path, b"script").unwrap();
        {
            let _script = TempScript { path: path.clone() };
        }
        assert!(!path.exists());
    }
}

impl Printer {
    pub fn print<I, S>(
        &self,
        targets: &[&str],
        content: &str,
        args: I,
    ) -> Result<(), Box<dyn Error>>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        let nodes: Vec<_> = SegmentsScanner::new(content).collect();
        match self {
            Self::DesugarDebug => {
                println!("{}", content);
                Ok(())
            }
            Self::Targets => {
                let segments =
                    graph::resolve_segments(&nodes, targets).map_err(target_not_found)?;
                for node in nodes {
                    if let Node::Segment { name, .. } = node {
                        if !segments.contains(name) {
                            continue;
                        }
                        println!("{}", name);
                        if let Some(desc) = node.description() {
                            for line in desc {
                                println!(" {}", line);
                            }
                        }
                    }
                }
                Ok(())
            }
            Self::Stdout => {
                let resolved = graph::resolve(&nodes, targets).map_err(target_not_found)?;
                print!("{}", resolved);
                Ok(())
            }
            Self::Executor => {
                let resolved = graph::resolve(&nodes, targets).map_err(target_not_found)?;
                let prefix: String = rand::rng()
                    .sample_iter(&Alphanumeric)
                    .take(5)
                    .map(char::from)
                    .collect();
                let path = Path::join(&env::temp_dir(), format!("mk-{}.tmp", prefix));
                let script = TempScript { path: path.clone() };
                {
                    let mut file = std::fs::File::create(&path)?;
                    let mut permissions = file.metadata()?.permissions();
                    permissions.set_mode(0o755);
                    file.set_permissions(permissions)?;
                    file.write_all(resolved.as_bytes())?;
                    file.flush()?;
                }
                let file_path = path.to_str().unwrap().to_string();
                // Ignore Ctrl+C/Ctrl+\ while waiting so mk reaps the child
                // and removes the temp file instead of dying mid-wait. The
                // child resets both dispositions to default before exec, so
                // the terminal signal still reaches it (an ignored
                // disposition would otherwise be inherited across exec).
                let prev_int = unsafe { libc::signal(libc::SIGINT, libc::SIG_IGN) };
                let prev_quit = unsafe { libc::signal(libc::SIGQUIT, libc::SIG_IGN) };
                let mut command = Command::new(file_path);
                command.args(args);
                unsafe {
                    command.pre_exec(|| {
                        libc::signal(libc::SIGINT, libc::SIG_DFL);
                        libc::signal(libc::SIGQUIT, libc::SIG_DFL);
                        Ok(())
                    });
                }
                let status = command.spawn().and_then(|mut child| child.wait());
                drop(script);
                // Restore dispositions before exiting or re-raising, as
                // `process::exit` below skips destructors.
                unsafe {
                    libc::signal(libc::SIGINT, prev_int);
                    libc::signal(libc::SIGQUIT, prev_quit);
                }
                let status = status?;
                match status.signal() {
                    Some(sig @ (libc::SIGINT | libc::SIGQUIT)) => {
                        let prev = if sig == libc::SIGINT {
                            prev_int
                        } else {
                            prev_quit
                        };
                        if prev == libc::SIG_DFL {
                            unsafe { libc::raise(sig) };
                        }
                        std::process::exit(128 + sig);
                    }
                    Some(sig) => std::process::exit(128 + sig),
                    None => {
                        let code = status.code().unwrap_or(1);
                        if code != 0 {
                            std::process::exit(code);
                        }
                    }
                }
                Ok(())
            }
        }
    }
}
