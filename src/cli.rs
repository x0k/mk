use std::env;
use std::fs;
use std::io::{IsTerminal, Read};
use std::path::{Path, PathBuf};

use clap::ArgMatches;
use clap::ValueHint;
use clap::{Arg, ArgAction, Command, value_parser};
use clap_complete::engine::{ArgValueCompleter, CompletionCandidate};
use clap_complete::env::CompleteEnv;
use clap_complete::{Generator, Shell, generate};
use glob::glob;

use super::node::Node;
use super::printer::Printer;
use super::segments_scanner::SegmentsScanner;
use super::syntax;

const DEFAULT_INPUT: &str = "[Mm]kfile*";

/// Reads the files matching `pattern`, searching upward from the current
/// directory for a relative pattern. Returns the concatenated content and
/// the directory it was found in, which becomes the execution directory
/// (scripts are written relative to the mkfile, not the invocation dir).
/// The process working directory is never changed.
pub fn read_content_from_files(
    pattern: &str,
) -> Result<(String, PathBuf), Box<dyn std::error::Error>> {
    let mut dir = env::current_dir()?;
    loop {
        let search_pattern = if Path::new(pattern).is_absolute() {
            pattern.to_owned()
        } else {
            dir.join(pattern).to_string_lossy().into_owned()
        };
        let mut filenames: Vec<_> = glob(&search_pattern)
            .map_err(|e| format!("invalid input pattern '{pattern}': {e}"))?
            .filter_map(Result::ok)
            .collect();
        if !filenames.is_empty() {
            filenames.sort();
            let mut files = Vec::new();
            for path in filenames {
                files.push(fs::read_to_string(path)?);
            }
            return Ok((files.join("\n"), dir));
        }
        if Path::new(pattern).is_absolute() || !dir.pop() {
            return Err("no mkfiles found".into());
        }
    }
}

/// Recovers the `--input`/`-I` value from the raw command line.
///
/// Value completers only receive the word being completed, never the
/// parsed values of sibling arguments, so the pattern `mk` will read is
/// re-derived here the way the shell typed it. Handles `-I value`,
/// `-Ivalue`, `--input value`, and `--input=value`; the last one wins, as
/// in clap. Scanning stops at `--`. An empty pattern counts as unset.
fn input_pattern_from_args<I>(args: I) -> Option<String>
where
    I: IntoIterator<Item = std::ffi::OsString>,
{
    let mut pattern = None;
    let mut iter = args.into_iter().peekable();
    let _ = iter.next(); // program name
    // clap_complete's shell wrappers pass the completed command line after
    // a literal `--`; skip that separator. A later `--` is the user's own
    // terminator and stops the scan below.
    if iter.peek().and_then(|arg| arg.to_str()) == Some("--") {
        let _ = iter.next();
    }
    while let Some(arg) = iter.next() {
        let Some(arg) = arg.to_str() else { continue };
        if arg == "--" {
            break;
        } else if let Some(value) = arg.strip_prefix("--input=") {
            pattern = Some(value.to_owned());
        } else if arg == "--input" || arg == "-I" {
            if let Some(value) = iter.next().and_then(|v| v.into_string().ok()) {
                pattern = Some(value);
            }
        } else if let Some(value) = arg.strip_prefix("-I") {
            pattern = Some(value.to_owned());
        }
    }
    pattern.filter(|pattern| !pattern.is_empty())
}

fn targets_completer(current: &std::ffi::OsStr) -> Vec<CompletionCandidate> {
    let Some(current) = current.to_str() else {
        return vec![];
    };
    let content = {
        let mut stdin = std::io::stdin();
        if stdin.is_terminal() {
            let pattern =
                input_pattern_from_args(env::args_os()).unwrap_or_else(|| DEFAULT_INPUT.to_owned());
            read_content_from_files(&pattern)
                .map(|(content, _)| content)
                .unwrap_or_default()
        } else {
            let mut input = String::new();
            stdin.read_to_string(&mut input).unwrap_or_default();
            input
        }
    };
    let content = syntax::desugar(content.as_str()).unwrap_or_default();
    SegmentsScanner::new(content.as_str())
        .filter_map(|node| match node {
            Node::Content(_) => None,
            Node::Segment { name, .. } => {
                if name.starts_with(current) {
                    Some(CompletionCandidate::new(name))
                } else {
                    None
                }
            }
        })
        .collect()
}

fn build_cli() -> Command {
    Command::new(env!("CARGO_PKG_NAME"))
        .version(env!("CARGO_PKG_VERSION"))
        .about(env!("CARGO_PKG_DESCRIPTION"))
        .arg(
            Arg::new("target")
                .help("target segment(s)")
                .add(ArgValueCompleter::new(targets_completer))
                .num_args(0..),
        )
        .arg(
            Arg::new("input")
                .help("input files glob pattern")
                .short('I')
                .long("input")
                .default_value(DEFAULT_INPUT)
                .value_hint(ValueHint::AnyPath),
        )
        .arg(
            Arg::new("printer")
                .short('P')
                .long("printer")
                .value_parser(value_parser!(Printer)),
        )
        .arg(
            Arg::new("generate-completions")
                .long("generate-completions")
                .action(ArgAction::Set)
                .value_parser(value_parser!(Shell)),
        )
        .arg(
            Arg::new("arguments")
                .help("Arguments passed to the executable script")
                .num_args(1..)
                .last(true),
        )
}

fn print_completions<G: Generator>(g: G, cmd: &mut Command) {
    generate(g, cmd, cmd.get_name().to_string(), &mut std::io::stdout());
}

pub fn get_matches() -> Result<Option<ArgMatches>, Box<dyn std::error::Error>> {
    CompleteEnv::with_factory(build_cli).complete();
    let matches = build_cli().get_matches();
    if let Some(generator) = matches.get_one::<Shell>("generate-completions").copied() {
        let mut cmd = build_cli();
        eprintln!("Generating completion file for {generator}...");
        print_completions(generator, &mut cmd);
        return Ok(None);
    }
    Ok(Some(matches))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pattern(args: &[&str]) -> Option<String> {
        input_pattern_from_args(args.iter().map(std::ffi::OsString::from))
    }

    #[test]
    fn input_pattern_defaults_when_flag_absent() {
        assert_eq!(pattern(&["mk", "ma"]), None);
        assert_eq!(pattern(&["mk", "-P", "executor", "ma"]), None);
        assert_eq!(pattern(&["mk", "-I"]), None);
    }

    #[test]
    fn input_pattern_accepts_all_flag_forms() {
        assert_eq!(
            pattern(&["mk", "-I", "alt*", "ma"]),
            Some("alt*".to_owned())
        );
        assert_eq!(pattern(&["mk", "-Ialt*", "ma"]), Some("alt*".to_owned()));
        assert_eq!(
            pattern(&["mk", "--input", "alt*", "ma"]),
            Some("alt*".to_owned())
        );
        assert_eq!(
            pattern(&["mk", "--input=alt*", "ma"]),
            Some("alt*".to_owned())
        );
    }

    #[test]
    fn input_pattern_last_value_wins_and_stops_at_double_dash() {
        assert_eq!(
            pattern(&["mk", "-I", "a*", "--input=b*", "ma"]),
            Some("b*".to_owned())
        );
        // The user's own `--` terminator hides everything after it.
        assert_eq!(pattern(&["mk", "mk", "--", "-I", "a*", "ma"]), None);
        assert_eq!(pattern(&["mk", "--input=", "ma"]), None);
    }

    #[test]
    fn input_pattern_skips_clap_complete_separator() {
        // Shell wrappers invoke `mk -- <words>` with _CLAP_COMPLETE_INDEX
        // pointing at the word being completed.
        assert_eq!(
            pattern(&["mk", "--", "mk", "-I", "alt*", "b"]),
            Some("alt*".to_owned())
        );
        assert_eq!(pattern(&["mk", "--", "mk", "b"]), None);
    }
}
