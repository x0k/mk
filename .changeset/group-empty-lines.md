---
default: major
---

# Empty lines inside groups no longer end the group

Inner segments separated by truly empty lines were silently lost: the group ended at the first empty line, and the remaining indented segments degraded to common content emitted for every target (executing a target would run the literal segment header as a shell command, and the lost target could not be resolved at all). Empty lines now belong to the group no matter what follows, so only a non-empty line dedented below the group indentation ends it — matching the grouping example in the README. Whitespace-only lines are still judged by indentation as before. Blank lines captured into a group are preserved as blank separators in the desugared output instead of producing bare group segments, and a trailing empty line desugars away.
