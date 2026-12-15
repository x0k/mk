---
default: patch
---

# Ctrl+C during execution now stops mk cleanly

Pressing Ctrl+C while a target runs used to kill mk mid-wait — leaking its temp script file — or, when mk was launched with SIGINT ignored, be swallowed by the whole script tree so the terminal froze until the session was killed. The executor now ignores SIGINT/SIGQUIT itself while waiting (the script child resets them to default, so the interrupt still reaches it), reaps the child, removes the temp file, and then re-raises the signal so the shell sees the usual interrupted exit; the temp file is also removed on every error path via a drop guard. Relatedly, mk now exits with the script's exit code instead of always succeeding, so failing targets fail the shell command. The signal handling, temp-file cleanup, and exit-code propagation are covered by integration tests that drive the real binary in its own process group.
