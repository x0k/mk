---
default: patch
---

# Duplicate segment definitions merge their dependencies

When a segment is defined more than once (the supported way to split its content around other segments), both bodies are still emitted, and the dependencies of *every* definition are now resolved. Previously only the last definition's dependencies were honored, so a dependency declared on an earlier part was silently dropped.
