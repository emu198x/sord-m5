# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.49.3](https://github.com/emu198x/sord-m5/compare/emu198x-runtime-sord-m5-v0.49.2...emu198x-runtime-sord-m5-v0.49.3) - 2026-12-31

### Fixed

- play noise at the right speed on the Sord M5

## [0.49.2](https://github.com/emu198x/sord-m5/compare/emu198x-runtime-sord-m5-v0.49.1...emu198x-runtime-sord-m5-v0.49.2) - 2026-12-30

### Performance

- run the Sord M5 with 57% less processor time

## [0.49.1](https://github.com/emu198x/sord-m5/compare/emu198x-runtime-sord-m5-v0.49.0...emu198x-runtime-sord-m5-v0.49.1) - 2026-12-30

### Dependencies

- updated the following local packages: emu198x-common-sord-m5, emu198x-machine-sord-m5-ntsc, emu198x-machine-sord-m5-pal

## [0.49.0](https://github.com/emu198x/sord-m5/compare/emu198x-runtime-sord-m5-v0.48.8...emu198x-runtime-sord-m5-v0.49.0) - 2026-12-22

### Added

- [**breaking**] recognise ROMs by checksum and move to shell 0.45

### Changed

- First release under the `emu198x-runtime-sord-m5` name. Until now the crate was
  `runtime-sord-m5`, versioned with the Emu198x suite and unpublished.

### Fixed

- Preserve cartridges staged before BIOS loading in version-6 saves, with explicit version-5 readers retaining live media and leaving legacy empty saves empty.

### Changed

- Advance live-machine snapshots to version 3 and rehydrate the Z80 walker sequence before resumed execution; version 2 cannot preserve accepted interrupt response identity

## [0.2.0](https://github.com/emu198x/emu198x/releases/tag/runtime-sord-m5-v0.2.0) - 2026-06-04

### Added

- Z80 group on the shared debug tools (9 machines + Sord M5)
- *(sord-m5)* operational parity — runtime crate, MCP server, shell-backed script

### Other

- *(release)* independent per-machine versioning, baseline 0.2.0
- rustfmt the workspace clean
- workspace clippy autofix sweep
