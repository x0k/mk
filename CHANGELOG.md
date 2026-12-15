# Changelog

All notable changes to mk are documented here. Versions follow [Semantic Versioning](https://semver.org/). Knope writes each section from the change files in `.changeset/`.


## 0.3.0 (2026-12-15)

### Breaking Changes

#### Empty lines inside groups no longer end the group

Inner segments separated by truly empty lines were silently lost: the group ended at the first empty line, and the remaining indented segments degraded to common content emitted for every target (executing a target would run the literal segment header as a shell command, and the lost target could not be resolved at all). Empty lines now belong to the group no matter what follows, so only a non-empty line dedented below the group indentation ends it — matching the grouping example in the README. Whitespace-only lines are still judged by indentation as before. Blank lines captured into a group are preserved as blank separators in the desugared output instead of producing bare group segments, and a trailing empty line desugars away.

_By Roman Krasilnikov ([`1b6f484`](https://github.com/x0k/mk/commit/1b6f484))._

## 0.2.1 (2026-12-15)

### Features

#### Target completions respect `--input`

Dynamic shell completions for target names now read the files selected by the `--input`/`-I` argument instead of always falling back to the default `mkfile` pattern, so completing after `mk -I 'alt*'` offers targets from the matching files. Completers only receive the word being completed, never sibling argument values, so the pattern is recovered by scanning the raw command line — all flag forms (`-I value`, `-Ivalue`, `--input value`, `--input=value`), last one wins — and the README note about completions ignoring `input` is removed.

_By Roman Krasilnikov ([`5819c11`](https://github.com/x0k/mk/commit/5819c11))._

### Fixes

#### Duplicate segment definitions merge their dependencies

When a segment is defined more than once (the supported way to split its content around other segments), both bodies are still emitted, and the dependencies of *every* definition are now resolved. Previously only the last definition's dependencies were honored, so a dependency declared on an earlier part was silently dropped.

_By Roman Krasilnikov ([`8cec49b`](https://github.com/x0k/mk/commit/8cec49b))._

#### Empty stdin is an error with a hint

When stdin is not a terminal and reads as empty (for example `/dev/null` in CI), mk now fails with an actionable error telling you to pipe content via stdin or specify files with `-I`/`--input`, instead of reporting a misleading "target not found" — or, worse, silently falling back to whatever mkfile is found upward and running it. Piped stdin with content, and terminal stdin, are unchanged.

_By Roman Krasilnikov ([`8cec49b`](https://github.com/x0k/mk/commit/8cec49b))._

#### Ctrl+C during execution now stops mk cleanly

Pressing Ctrl+C while a target runs used to kill mk mid-wait — leaking its temp script file — or, when mk was launched with SIGINT ignored, be swallowed by the whole script tree so the terminal froze until the session was killed. The executor now ignores SIGINT/SIGQUIT itself while waiting (the script child resets them to default, so the interrupt still reaches it), reaps the child, removes the temp file, and then re-raises the signal so the shell sees the usual interrupted exit; the temp file is also removed on every error path via a drop guard. Relatedly, mk now exits with the script's exit code instead of always succeeding, so failing targets fail the shell command. The signal handling, temp-file cleanup, and exit-code propagation are covered by integration tests that drive the real binary in its own process group.

_By Roman Krasilnikov ([`c5c5f2f`](https://github.com/x0k/mk/commit/c5c5f2f))._

#### Invalid input patterns are reported as errors

Passing a malformed glob pattern to `--input` (such as `-I '['`) used to panic with a backtrace; mk now reports it as a regular error. The search for input files no longer changes the process working directory — the executor runs the script in the directory the mkfile was found in, as before — and the `rand` and `once_cell` dependencies are dropped (temp scripts are named by process id and created exclusively, character classes are plain matches).

_By Roman Krasilnikov ([`80d4428`](https://github.com/x0k/mk/commit/80d4428))._

#### Releases are automated with Knope

Releases are now prepared by Knope: change files in `.changeset/` describe each change, the `prepare-release` workflow keeps a release pull request up to date on `master`, and merging it tags the version, builds binaries for Linux and macOS, and publishes them with the GitHub release. The version in `Cargo.toml` remains the single source of truth — the flake and the CLI both read it from there. Run `mk release-document` to record a change for the next release.

_By Roman Krasilnikov ([`d083853`](https://github.com/x0k/mk/commit/d083853))._
