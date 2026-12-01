# sord-m5

The Sord M5 family: its shared wiring, the NTSC and PAL boards, and the headless runtime.

| Crate | Registry |
|---|---|
| [`emu198x-common-sord-m5`](crates/emu198x-common-sord-m5) | [crates.io](https://crates.io/crates/emu198x-common-sord-m5) |
| [`emu198x-machine-sord-m5-ntsc`](crates/emu198x-machine-sord-m5-ntsc) | [crates.io](https://crates.io/crates/emu198x-machine-sord-m5-ntsc) |
| [`emu198x-machine-sord-m5-pal`](crates/emu198x-machine-sord-m5-pal) | [crates.io](https://crates.io/crates/emu198x-machine-sord-m5-pal) |
| [`emu198x-runtime-sord-m5`](crates/emu198x-runtime-sord-m5) | [crates.io](https://crates.io/crates/emu198x-runtime-sord-m5) |

Part of [Emu198x](https://github.com/emu198x/emu198x), a family of
cycle-accurate retro-computing emulators. Used by the Emu198x Sord M5 binary and the browser fleet.

Each crate is versioned on its own and bumps only when it changes. Releases go
through release-plz: merging its release pull request tags the crate and
publishes it.

Licensed GPL-2.0-or-later.
