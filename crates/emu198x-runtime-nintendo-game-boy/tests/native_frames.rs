//! A safety timeout is elapsed machine time, never a completed LCD frame.
mod common;
use emu198x_runtime_nintendo_game_boy::{GameBoyRuntime, Model};
use emu198x_shell::{
    AudioCapture, AudioPacket, AudioSink, FramePacket, FrameSink, HeadlessSession, HostIo,
    LatestFrameCapture, MachineCore, MachineError, MediaImage, MediaKind, MediaSet, NullTraceSink,
    StopReason,
};

#[derive(Default)]
struct Frames(usize);
impl FrameSink for Frames {
    fn push_frame(&mut self, _: FramePacket<'_>) -> Result<(), MachineError> {
        self.0 += 1;
        Ok(())
    }
}
#[derive(Default)]
struct Audio(usize);
impl AudioSink for Audio {
    fn push_audio(&mut self, packet: AudioPacket<'_>) -> Result<(), MachineError> {
        self.0 += packet.samples.len();
        Ok(())
    }
}

#[test]
fn lcd_off_stops_without_a_fake_frame_and_resumes_after_restore() {
    let mut runtime = GameBoyRuntime::blank(Model::Dmg);
    let rom = common::loop_rom();
    let mut media = MediaSet::new();
    media.push(MediaImage::new("cartridge", MediaKind::Cartridge, &rom));
    runtime.load_media(&media).expect("cartridge");
    runtime.machine_mut().expect("machine").poke(0xFF40, 0);
    let state = runtime.snapshot().expect("LCD-off state");
    let mut restored = GameBoyRuntime::blank(Model::Dmg);
    restored.restore(&state).expect("restore");
    for live in [&mut runtime, &mut restored] {
        let mut frames = Frames::default();
        let mut audio = Audio::default();
        let before = live.time();
        let mut host = HostIo {
            input_events: &[],
            frame_sink: &mut frames,
            audio_sink: &mut audio,
            trace_sink: &mut NullTraceSink,
        };
        let result = live.run_frame(&mut host).expect("bounded attempt");
        assert_eq!(result.stop_reason, StopReason::NoFrame);
        assert!(live.time() > before, "CPU still advances");
        assert_eq!(frames.0, 0);
        assert!(audio.0 > 0, "elapsed audio is retained");
        live.machine_mut().expect("machine").poke(0xFF40, 0x91);
        let mut host = HostIo {
            input_events: &[],
            frame_sink: &mut frames,
            audio_sink: &mut audio,
            trace_sink: &mut NullTraceSink,
        };
        assert_eq!(
            live.run_frame(&mut host).expect("LCD field").stop_reason,
            StopReason::ReachedTarget
        );
        assert_eq!(frames.0, 1);
    }
    assert_eq!(
        runtime.snapshot().expect("live"),
        restored.snapshot().expect("replayed")
    );
}

/// A fixture-free cartridge disables the LCD, spends several field periods
/// executing a CPU delay, then enables it again. No host poke re-enables it.
fn lcd_off_loading_rom() -> Vec<u8> {
    let mut rom = common::loop_rom();
    rom[0x0100..0x0103].copy_from_slice(&[0xC3, 0x50, 0x01]); // JP $0150
    let program = [
        0xAF, // XOR A
        0xE0, 0x40, // LDH ($FF40), A: LCD off
        0x01, 0x00, 0x40, // LD BC, $4000
        0x0B, // delay: DEC BC
        0x78, // LD A, B
        0xB1, // OR C
        0x20, 0xFB, // JR NZ, delay
        0x3E, 0x91, // LD A, $91
        0xE0, 0x40, // LDH ($FF40), A: LCD on
        0x18, 0xFE, // JR forever
    ];
    rom[0x0150..0x0150 + program.len()].copy_from_slice(&program);
    rom
}

#[test]
fn headless_native_frames_resume_after_a_cartridge_lcd_off_interval() {
    let rom = lcd_off_loading_rom();
    let loaded = || {
        let mut runtime = GameBoyRuntime::blank(Model::Dmg);
        let mut media = MediaSet::new();
        media.push(MediaImage::new("cartridge", MediaKind::Cartridge, &rom));
        runtime.load_media(&media).expect("cartridge");
        runtime
    };

    // Independent control: step the original exact runtime primitive.
    let mut direct = loaded();
    let mut frames = LatestFrameCapture::default();
    let mut audio = AudioCapture::default();
    let mut misses = 0;
    for _ in 0..120 {
        if frames.frames_seen() == 3 {
            break;
        }
        let before = direct.time();
        let fields_before = frames.frames_seen();
        let result = direct
            .run_frame(&mut HostIo {
                input_events: &[],
                frame_sink: &mut frames,
                audio_sink: &mut audio,
                trace_sink: &mut NullTraceSink,
            })
            .expect("bounded runtime attempt");
        assert!(direct.time() > before);
        assert_eq!(result.reached, direct.time());
        match result.stop_reason {
            StopReason::NoFrame => {
                misses += 1;
                assert_eq!(frames.frames_seen(), fields_before);
            }
            StopReason::ReachedTarget => assert_eq!(frames.frames_seen(), fields_before + 1),
            other => panic!("unexpected stop: {other:?}"),
        }
    }
    assert!(misses >= 2, "the cartridge must exercise LCD-off retries");
    assert_eq!(frames.frames_seen(), 3);
    assert!(!audio.audio().expect("direct audio").samples.is_empty());

    for traced in [false, true] {
        // A deliberately incorrect pacing hint cannot determine frame count.
        let mut session = HeadlessSession::new(loaded(), 1);
        let result = if traced {
            session.run_frames_with_trace_sink(3, &mut NullTraceSink)
        } else {
            session.run_frames(3)
        }
        .expect("headless native frames");
        assert_eq!(result.stop_reason, StopReason::ReachedTarget);
        assert_eq!(session.native_frames_completed(), 3);
        assert_eq!(session.frames_emitted(), 3);
        assert_eq!(result.reached, direct.time());
        assert_eq!(session.time(), direct.time());
        assert_eq!(
            session.machine().snapshot().expect("session snapshot"),
            direct.snapshot().expect("direct snapshot")
        );
        assert_eq!(session.latest_frame(), frames.frame());
        assert!(session.screenshot_png_bytes().is_ok());
        assert_eq!(
            session.audio_wav_bytes().expect("session audio"),
            audio.wav_bytes().expect("direct audio")
        );
    }
}
