---
default: patch
---

# Invalid input patterns are reported as errors

Passing a malformed glob pattern to `--input` (such as `-I '['`) used to panic with a backtrace; mk now reports it as a regular error. The search for input files no longer changes the process working directory — the executor runs the script in the directory the mkfile was found in, as before — and the `rand` and `once_cell` dependencies are dropped (temp scripts are named by process id and created exclusively, character classes are plain matches).
