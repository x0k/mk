---
default: patch
---

# Releases are automated with Knope

Releases are now prepared by Knope: change files in `.changeset/` describe each change, the `prepare-release` workflow keeps a release pull request up to date on `master`, and merging it tags the version, builds binaries for Linux and macOS, and publishes them with the GitHub release. The version in `Cargo.toml` remains the single source of truth — the flake and the CLI both read it from there. Run `mk release-document` to record a change for the next release.
