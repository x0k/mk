---
default: minor
---

# Target completions respect `--input`

Dynamic shell completions for target names now read the files selected by the `--input`/`-I` argument instead of always falling back to the default `mkfile` pattern, so completing after `mk -I 'alt*'` offers targets from the matching files. Completers only receive the word being completed, never sibling argument values, so the pattern is recovered by scanning the raw command line — all flag forms (`-I value`, `-Ivalue`, `--input value`, `--input=value`), last one wins — and the README note about completions ignoring `input` is removed.
