# sord-m5

The Sord M5 home computer: its shared wiring, the NTSC and PAL boards, and a
headless runtime, as Rust crates you can use on their own.

| Crate | What it is | Registry |
|---|---|---|
| [`emu198x-common-sord-m5`](https://github.com/emu198x/sord-m5/tree/main/crates/emu198x-common-sord-m5) | The shared wiring: Z80, TMS9918-family video, SN76489 sound and Z80 CTC | [crates.io](https://crates.io/crates/emu198x-common-sord-m5) |
| [`emu198x-machine-sord-m5-ntsc`](https://github.com/emu198x/sord-m5/tree/main/crates/emu198x-machine-sord-m5-ntsc) | The NTSC board | [crates.io](https://crates.io/crates/emu198x-machine-sord-m5-ntsc) |
| [`emu198x-machine-sord-m5-pal`](https://github.com/emu198x/sord-m5/tree/main/crates/emu198x-machine-sord-m5-pal) | The PAL board | [crates.io](https://crates.io/crates/emu198x-machine-sord-m5-pal) |
| [`emu198x-runtime-sord-m5`](https://github.com/emu198x/sord-m5/tree/main/crates/emu198x-runtime-sord-m5) | Family metadata and the headless runtime wrapper | [crates.io](https://crates.io/crates/emu198x-runtime-sord-m5) |

Part of [Emu198x](https://emu198x.github.io/), a family of cycle-accurate
retro-computing emulators. The Emu198x Sord M5 binary and the browser fleet
use these crates.

## What it models

This is a whole machine, not a single chip. `emu198x-common-sord-m5` wires
together:

- **CPU:** a pin-driven Z80.
- **Video:** a TMS9918-family VDP.
- **Sound:** an SN76489.
- **Interrupts and timers:** a Z80 CTC. The VDP's interrupt pin feeds CTC
  channel 3, and the CTC supplies the Z80 interrupt and IM 2 vector.
- **Memory:** the 8 KB monitor ROM at `$0000`, a cartridge window at
  `$2000-$6FFF` (up to 20 KB), 4 KB of system RAM at `$7000`, and optional
  cartridge RAM at `$8000-$BFFF`. The monitor ROM alone leaves the screen
  blank. BASIC-I is a separate cartridge.
- **Keyboard and joystick:** seven keyboard rows read at `$30-$36`, with the
  joystick at `$37`.

The two machine crates bind that wiring to one board each, at compile time.
The NTSC board runs 262 scanlines a frame and the PAL board 313, at 228
T-states a scanline. Both use a 3,579,545 Hz CPU and PSG clock. A save from
the other board is rejected. `emu198x-runtime-sord-m5` wraps the boards for
the Emu198x shell and keeps the version-5 save format.

The crates take the monitor ROM from the caller. None ships a ROM.

The runtime recognises the ROMs in MAME's `m5` and `m5p` sets by checksum, so it
finds them in the ROM directory as zips or loose files under any name.

They model the Sord M5 as the source describes it. The source does not
distinguish chip or board revisions, and I have not checked whether any
revision behaves differently.

## Using it

```rust
use emu198x_machine_sord_m5_ntsc::SordM5;

// A tiny guest in the monitor-ROM slot: DI, then HALT.
let mut rom = vec![0; 8192];
rom[..2].copy_from_slice(&[0xF3, 0x76]);

let mut m5 = SordM5::new(rom, Vec::new()); // monitor ROM, no cartridge
let tstates = m5.run_frame();
let pixels = m5.framebuffer();
```

Use `emu198x-machine-sord-m5-pal` for the PAL board. The API documentation is
on docs.rs for the
[NTSC board](https://docs.rs/emu198x-machine-sord-m5-ntsc),
the [PAL board](https://docs.rs/emu198x-machine-sord-m5-pal),
the [shared wiring](https://docs.rs/emu198x-common-sord-m5) and the
[runtime](https://docs.rs/emu198x-runtime-sord-m5).

## How it is checked

Each row is a group of tests in the crates'
[`tests/`](https://github.com/emu198x/sord-m5/tree/main/crates) directories. The
manufacturer's ROM is copyrighted, so tests that need it are marked
`#[ignore]` and do not run in CI. "Reference emulator" means MAME, which is an
implementation, not a measurement of hardware.

| Area | Checked against |
|---|---|
| I/O port decoding and mirrors | *Sord BASIC-G* appendix H, the M5C-01 schematic, and MAME's `m5.cpp`. Both machine crates. |
| Z80 speed | A `NOP` costing four T-states. The test names no source for the figure. Both machine crates. |
| Start-up with no manufacturer ROM | A guest ROM written for this project. It shows the machine runs code and draws a frame; it does not show the real firmware boots. Both machine crates. |
| PAL clock and audio rate | MAME's common M5 clock. 3,579,545 T-states give 48,000 audio samples. PAL board. |
| PAL boot, frame interrupts, BASIC-I and Dig Dug | MAME's European monitor `sordint.ic21`, SHA-1 `ac042c4ae8272ad6abe09ae83492ef9a0026d0b2`. These tests need the licensed ROM and are ignored by default. PAL board. |
| Monitor ROM and cartridge boot, Dig Dug round | Real firmware and cartridges, which the tests expect on the local machine. Ignored by default. Both machine crates. |
| Keyboard port trace | The test prints which ports the monitor ROM reads and writes. It asserts only that the ROM touched the I/O range. Ignored by default. Both machine crates. |
| Saves | Frozen pre-split version-5 states and their observations. The capture revision is their provenance; they are not a hardware oracle. Runtime crate. |
| Runtime behaviour | Round-trip, staged-cartridge, board-identity and model-switching tests, against this crate's own expectations. Runtime crate. |

No test here compares the crate with a recording from a real Sord M5.

## Known accuracy bugs

Every Emu198x chip shares one issue tracker, in the
[emulator's repository](https://github.com/emu198x/emu198x/issues?q=is%3Aissue%20is%3Aopen%20label%3Achip%3Asord-m5),
where this repository's issues carry the `chip:sord-m5` label. This list was
last checked against it on 10 December 2026.

- **Old PAL saves carry the wrong PSG clock.** An earlier build stored an
  erroneous PSG clock in PAL saves. Restoring one still gives 48,441 audio
  samples for a runtime second, where a new save gives 48,000. The
  constructor is fixed; old state is not repaired. Whether to migrate or
  reject old saves is not yet decided.
  ([emu198x#252](https://github.com/emu198x/emu198x/issues/252))

## Uncertainties

These are places where I don't know that the crates are right.

- **PAL timing against hardware.** MAME's European configuration patches the
  monitor's interrupt polling. Its configuration is not proof that the
  unpatched ROM runs with the right timing, so I have not qualified the
  physical start-up and interrupt timing.
  ([emu198x#252](https://github.com/emu198x/emu198x/issues/252))
- **CTC channels 1 and 2, the CTC-to-VDP phase, and the PSG output.** The PAL
  observations cover CTC channel 3 and the PSG sample rate. The channel 1 and
  2 time constants, the dot phase between the CTC and the VDP, and the SN76489
  audio output are not qualified.
  ([emu198x#2541](https://github.com/emu198x/emu198x/issues/2541))
- **Clock phase.** The source records the CPU, PSG and VDP rates as the
  implemented rates, not as a claim of hardware-measured phase.

## Not modelled

- **Cassette port.** The monitor ROM reads `$50` as cassette and printer
  status. The crate does not implement it.
  ([emu198x#250](https://github.com/emu198x/emu198x/issues/250))
- **Centronics printer port.** The `$40` data latch is not implemented.
  ([emu198x#250](https://github.com/emu198x/emu198x/issues/250))
- **The `$30` expansion paging latch.** It is not implemented. The issue
  describes it as the paging latch of the 64KBF expansion RAM, not a
  cartridge bank select.
  ([emu198x#249](https://github.com/emu198x/emu198x/issues/249))
- **Cartridge banking.** A cartridge is mapped flat into `$2000-$6FFF`. No
  bank switching exists, and the runtime does not support images larger than
  the window. No larger or banked cartridge has been identified yet.
  ([emu198x#249](https://github.com/emu198x/emu198x/issues/249))

## Reporting a difference from real hardware

Open an issue on
[emu198x/emu198x](https://github.com/emu198x/emu198x/issues/new/choose),
whether you use these crates on their own or inside the emulator. This
repository takes pull requests but not issues, so that every report is in
one place and nobody has to know which part is at fault before filing.

The most useful reports name the Sord M5 model and region, include the
program or register sequence, and say what real hardware does and how you
know: a manual page, a recording, or a test from a suite.

## Contributing

See the [contributing guide](https://github.com/emu198x/.github/blob/main/CONTRIBUTING.md).
A fix should cite the hardware source it follows and come with a test that
fails without it.

## Releases and licence

Each crate is versioned on its own and bumps only when it changes; see the
changelog in each crate's directory, for example the
[runtime's](https://github.com/emu198x/sord-m5/blob/main/crates/emu198x-runtime-sord-m5/CHANGELOG.md).
Releases go through release-plz: merging its release pull request tags the
crates and publishes them.

Licensed GPL-2.0-or-later.
