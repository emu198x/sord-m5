//! Frozen pre-split v5 states and observations from ee937d475.
use emu198x_runtime_sord_m5::{M5Runtime, Model};
use emu198x_shell::{
    AudioPacket, AudioSink, FramePacket, FrameSink, HostIo, MachineCore, MachineError,
    NullTraceSink, StopReason,
};
use std::path::PathBuf;
#[derive(Default)]
struct Audio(Vec<u8>);
impl AudioSink for Audio {
    fn push_audio(&mut self, p: AudioPacket<'_>) -> Result<(), MachineError> {
        for sample in p.samples {
            self.0.extend(sample.to_bits().to_le_bytes());
        }
        Ok(())
    }
}
#[derive(Default)]
struct Frames(Vec<u64>);
impl FrameSink for Frames {
    fn push_frame(&mut self, p: FramePacket<'_>) -> Result<(), MachineError> {
        assert!(!p.pixels.is_empty());
        self.0.push(p.timestamp.get());
        Ok(())
    }
}
fn fixture(id: &str, suffix: &str) -> Vec<u8> {
    std::fs::read(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../../test-data/sord-m5/split-v5/{id}.{suffix}")),
    )
    .expect("frozen pre-split observation")
}
// Compare every legacy hardware byte after removing only the new envelope
// field and version. This is a test oracle, never a production v5 writer.
fn legacy_metadata(bytes: &[u8]) -> Vec<u8> {
    let (version, time, model, machine, staged): (
        u16,
        u64,
        String,
        Option<emu198x_common_sord_m5::M5State>,
        Option<Vec<u8>>,
    ) = postcard::from_bytes(bytes).expect("current envelope");
    assert_eq!(version, 7);
    assert!(staged.is_none(), "live machine owns its cartridge");
    postcard::to_allocvec(&(5_u16, time, model, machine)).expect("legacy metadata")
}
// The frozen states also hold every per-channel PSG sample the old chip crate
// kept and nobody read. emu198x-ti-sn76489 0.1.2 drops those when the audio is
// taken, so take it from both states and compare everything that is left.
fn without_untaken_audio(model: Model, state: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let mut runtime = M5Runtime::blank(model);
    runtime.restore(state).expect("saved state");
    let machine = runtime.machine_mut().expect("machine");
    let taken = machine.take_audio_buffer();
    let taken = taken.iter().flat_map(|s| s.to_bits().to_le_bytes());
    let taken = taken.collect();
    (runtime.snapshot().expect("drained state"), taken)
}
fn identical(actual: &[u8], expected: &[u8], what: &str) {
    assert_eq!(actual.len(), expected.len(), "{what} length");
    let first = actual.iter().zip(expected).position(|(a, b)| a != b);
    assert!(first.is_none(), "{what} differs at {first:?}");
}
/// `identical`, but for the noise generator. The states were frozen when the
/// SN76489's fixed noise rates were nearly twice too fast (emu198x/emu198x#211),
/// so its counter, shift register and levels have moved on by a different
/// amount since. They are saved side by side, in five bytes at most.
fn identical_but_noise(actual: &[u8], expected: &[u8], what: &str) {
    let same = |(a, b): &(&u8, &u8)| a == b;
    let before = actual.iter().zip(expected).take_while(same).count();
    let after = (actual[before..].iter().rev())
        .zip(expected[before..].iter().rev())
        .take_while(same)
        .count();
    let changed = actual.len().max(expected.len()) - before - after;
    assert!(changed <= 5, "{what}: {changed} bytes differ from {before}");
}
#[test]
fn pre_split_v5_states_replay_identical_cpu_video_audio_and_inputs() {
    for model in Model::ALL {
        let id = model.model_id();
        let initial = fixture(id, "state");
        let mut runtime = M5Runtime::blank(model);
        runtime.restore(&initial).expect("v5 restore");
        identical(
            &legacy_metadata(&runtime.snapshot().expect("current encode")),
            &initial,
            "initial state",
        );
        let mut audio = Audio::default();
        let mut frames = Frames::default();
        for _ in 0..3 {
            let before = frames.0.len();
            let result = runtime
                .run_frame(&mut HostIo {
                    input_events: &[],
                    frame_sink: &mut frames,
                    audio_sink: &mut audio,
                    trace_sink: &mut NullTraceSink,
                })
                .expect("native field");
            assert_eq!(result.stop_reason, StopReason::ReachedTarget);
            assert_eq!(frames.0.len(), before + 1);
        }
        let expected_times: Vec<u64> =
            serde_json::from_slice(&fixture(id, "times.json")).expect("times");
        assert_eq!(expected_times.len(), 3);
        assert_eq!(frames.0, expected_times);
        let machine = runtime.machine().expect("machine");
        assert_eq!(machine.peek(0x7100), 0x20);
        assert_eq!(machine.peek(0x7101), 2);
        let pixels: Vec<u8> = machine
            .framebuffer()
            .iter()
            .flat_map(|p| p.to_le_bytes())
            .collect();
        assert!(
            machine
                .framebuffer()
                .iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len()
                > 1,
            "guest produces real pixel content"
        );
        assert!(
            audio
                .0
                .as_chunks::<4>()
                .0
                .iter()
                .any(|p| f32::from_le_bytes(*p).abs() > 0.000_001),
            "guest produces audible samples"
        );
        identical(&pixels, &fixture(id, "pixels"), "video");
        identical(&audio.0, &fixture(id, "audio"), "audio");
        let continued = runtime.snapshot().expect("continued state");
        let (actual, actual_audio) = without_untaken_audio(model, &continued);
        let (expected, expected_audio) = without_untaken_audio(model, &fixture(id, "after.state"));
        identical(&actual_audio, &expected_audio, "continued audio");
        identical_but_noise(&actual, &expected, "continued state");
    }
}

/// Version 6 wrote a live machine as version 5 did, then said that no
/// cartridge was staged.
#[test]
fn a_version_6_save_restores_what_version_5_held() {
    for model in Model::ALL {
        let v5 = fixture(model.model_id(), "state");
        let mut v6 = v5.clone();
        v6[0] = 6;
        v6.push(0);
        let resaved = [v5, v6].map(|save| {
            let mut runtime = M5Runtime::blank(model);
            runtime.restore(&save).expect("older save");
            runtime.snapshot().expect("current save")
        });
        assert_eq!(resaved[0][0], 7);
        assert!(resaved[0] == resaved[1], "{}", model.model_id());
    }
}
