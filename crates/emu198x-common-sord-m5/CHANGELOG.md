# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.49.3](https://github.com/emu198x/sord-m5/compare/emu198x-common-sord-m5-v0.49.2...emu198x-common-sord-m5-v0.49.3) - 2026-12-31

### Fixed

- play noise at the right speed on the Sord M5

## [0.49.2](https://github.com/emu198x/sord-m5/compare/emu198x-common-sord-m5-v0.49.1...emu198x-common-sord-m5-v0.49.2) - 2026-12-30

### Performance

- run the Sord M5 with 57% less processor time

## [0.49.1](https://github.com/emu198x/sord-m5/compare/emu198x-common-sord-m5-v0.49.0...emu198x-common-sord-m5-v0.49.1) - 2026-12-30

### Performance

- run the Sord M5 with about 40% less processor time

## [0.49.0](https://github.com/emu198x/sord-m5/compare/emu198x-common-sord-m5-v0.48.8...emu198x-common-sord-m5-v0.49.0) - 2026-12-22

### Added

- [**breaking**] recognise ROMs by checksum and move to shell 0.45

### Changed

- First release under the `emu198x-common-sord-m5` name. Until now the crate was
  `common-sord-m5`, versioned with the Emu198x suite and unpublished.

## [0.2.0](https://github.com/emu198x/emu198x/releases/tag/machine-sord-m5-v0.2.0) - 2026-06-04

### Added

- Z80 group on the shared debug tools (9 machines + Sord M5)
- Sord M5 boots through the Z80 CTC + MCP debug surface
- *(sord-m5)* operational parity — runtime crate, MCP server, shell-backed script
- *(emu198x-sord-m5)* headless runner + honestly-broken boot smoke
- *(machine-sord-m5)* fresh-write Sord M5 machine wiring

### Fixed

- *(z80)* reliable single-instruction stepping via a retirement counter

### Other

- *(release)* independent per-machine versioning, baseline 0.2.0
- *(z80)* collapse per-machine stepping into a shared Z80Stepper trait
- tail of the clippy autofix sweep
