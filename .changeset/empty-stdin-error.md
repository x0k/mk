---
default: patch
---

# Empty stdin is an error with a hint

When stdin is not a terminal and reads as empty (for example `/dev/null` in CI), mk now fails with an actionable error telling you to pipe content via stdin or specify files with `-I`/`--input`, instead of reporting a misleading "target not found" — or, worse, silently falling back to whatever mkfile is found upward and running it. Piped stdin with content, and terminal stdin, are unchanged.
