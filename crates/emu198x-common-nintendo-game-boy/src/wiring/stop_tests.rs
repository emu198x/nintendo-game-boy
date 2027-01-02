//! STOP: what it does in each state of the machine, and how the clocks run
//! through a speed switch.
//!
//! The states follow the chart in Pan Docs, "Using the STOP Instruction".
//! The clock values come from the AGE test ROMs `spsw-div` and
//! `spsw-tima-cgbE`, which Christoph Sprenger verified on a CPU CGB E.

#![allow(clippy::unwrap_used)]

use super::*;

/// `EI` or `NOP` at `$0150`, then the STOP at `$0151`. Its second byte is
/// `INC B`, and `INC C` follows.
const STOP_AT: u16 = 0x0151;

fn machine(profile: BootProfile, cgb_flag: u8, code: &[u8]) -> GameBoyState {
    let mut rom = vec![0x00; 0x8000];
    rom[0x0100..0x0104].copy_from_slice(&[0x00, 0xC3, 0x50, 0x01]);
    rom[0x0143] = cgb_flag;
    rom[0x0150..0x0150 + code.len()].copy_from_slice(code);
    rom[0x014D] = rom[0x0134..=0x014C]
        .iter()
        .fold(0, |sum: u8, byte| sum.wrapping_sub(*byte).wrapping_sub(1));
    let (_, mut gb) = GameBoyState::from_rom_with_boot_profile(rom, profile).unwrap();
    gb.write_io(0xFF40, 0);
    gb.if_reg = 0;
    gb.ie_reg = 0;
    gb.cpu.ime = false;
    gb
}

/// Steps until the CPU has just decoded the instruction at `pc`.
fn run_to(gb: &mut GameBoyState, pc: u16) {
    for _ in 0..100_000 {
        gb.step_m_cycle();
        if gb.cpu.pc == pc.wrapping_add(1) && gb.cpu.addr != pc && !gb.cpu.halt_mode {
            return;
        }
    }
    panic!("never reached {pc:#06X}");
}

#[derive(Debug, PartialEq)]
enum Mode {
    Running,
    Halt,
    Stop,
}

#[derive(Debug, PartialEq)]
struct Outcome {
    mode: Mode,
    /// Where the CPU goes on from.
    length: u16,
    div_reset: bool,
    switched: bool,
}

#[test]
fn stop_follows_the_chart_in_every_state() {
    for (profile, cgb_flag) in [
        (BootProfile::DmgAbc, 0x00),
        (BootProfile::Cgb, 0x00),
        (BootProfile::Cgb, 0x80),
    ] {
        for case in 0..16 {
            let [ime, pending, held, key1] = [1, 2, 4, 8].map(|bit| case & bit != 0);
            let armed = key1 && cgb_flag != 0;
            let state = format!(
                "{profile:?} flag {cgb_flag:02X}, IME {ime}, pending {pending}, \
                 held {held}, KEY1 {key1}"
            );
            if ime && pending && armed && !held {
                // The chart has the CPU glitch here.
                continue;
            }
            let first = if ime { 0xFB } else { 0x00 };
            let code = [first, 0x10, 0x04, 0x0C, 0x00, 0x18, 0xFE];
            let mut gb = machine(profile, cgb_flag, &code);
            gb.write_io(0xFF00, 0x10); // the action buttons
            gb.write_io(0xFF4D, u8::from(key1));
            gb.set_button(JoypadButton::A, held);
            // A button that is not selected must make no difference.
            gb.set_button(JoypadButton::Left, true);
            gb.step_m_cycle();
            gb.if_reg = 0;
            (gb.cpu.b, gb.cpu.c) = (0, 0);
            run_to(&mut gb, 0x0150);
            gb.timer.counter = 0x5500;
            if pending {
                gb.ie_reg = IF_SERIAL;
                gb.if_reg = IF_SERIAL;
            }
            // The STOP is decoded, and then acts.
            gb.step_m_cycle();
            assert_eq!(gb.cpu.opcode, 0x10, "{state}");
            assert_eq!(gb.cpu.ime, ime, "{state}");
            gb.step_m_cycle();

            let mode = if gb.in_stop_mode() {
                Mode::Stop
            } else if gb.cpu.halt_mode {
                Mode::Halt
            } else {
                Mode::Running
            };
            let expected = Outcome {
                mode: match (held || armed, pending) {
                    (false, _) => Mode::Stop,
                    (true, false) => Mode::Halt,
                    (true, true) => Mode::Running,
                },
                length: if pending { 1 } else { 2 },
                div_reset: !held,
                switched: armed && !held,
            };
            // Let the CPU go on, and see what it runs.
            let div_reset = gb.timer.counter < 0x100;
            let switched = gb.double_speed();
            match mode {
                Mode::Stop => {
                    let before = (gb.cpu.pc, gb.timer.counter);
                    for _ in 0..1000 {
                        gb.step_m_cycle();
                    }
                    assert_eq!((gb.cpu.pc, gb.timer.counter), before, "{state}");
                    gb.set_button(JoypadButton::A, true);
                }
                Mode::Halt => {
                    for _ in 0..1000 {
                        gb.step_m_cycle();
                        assert!(gb.cpu.halt_mode, "{state}");
                    }
                    gb.ie_reg = IF_SERIAL;
                    gb.if_reg = IF_SERIAL;
                }
                Mode::Running => {}
            }
            let interrupted = ime && (pending || mode == Mode::Halt);
            let sp = gb.cpu.sp;
            for _ in 0..12 {
                gb.step_m_cycle();
            }
            let length = if interrupted {
                let low = gb.bus_read(sp.wrapping_sub(2));
                u16::from_le_bytes([low, gb.bus_read(sp.wrapping_sub(1))]) - STOP_AT
            } else {
                assert_eq!(gb.cpu.c, 1, "{state}: INC C runs");
                2 - u16::from(gb.cpu.b)
            };
            assert_eq!(
                Outcome {
                    mode,
                    length,
                    div_reset,
                    switched
                },
                expected,
                "{state}"
            );
        }
    }
}

#[test]
fn a_button_that_wakes_stop_asks_for_the_joypad_interrupt() {
    let mut gb = machine(BootProfile::DmgAbc, 0, &[0x00, 0x10, 0x00, 0x18, 0xFE]);
    gb.write_io(0xFF00, 0x10);
    for _ in 0..20 {
        gb.step_m_cycle();
    }
    assert!(gb.in_stop_mode());
    assert_eq!(gb.if_reg, 0);
    gb.set_button(JoypadButton::A, true);
    for _ in 0..3 {
        gb.step_m_cycle();
    }
    assert_eq!(gb.if_reg, IF_JOYPAD);
}

fn load(code: &mut Vec<u8>, register: u8, value: u8) {
    code.extend([0x3E, value, 0xE0, register]); // LD A,n; LDH (n),A
}

/// As AGE's ROMs switch speed.
fn switch_speed(code: &mut Vec<u8>) {
    load(code, 0x00, 0x30);
    load(code, 0x4D, 1);
    code.extend([0x10, 0x00]);
}

/// Runs `test` from normal speed and from double speed. It ends by leaving
/// what it read in A.
fn read_after(test: &[u8], from_double: bool) -> u8 {
    let mut code = vec![];
    if from_double {
        switch_speed(&mut code);
    }
    code.extend(test);
    let end = 0x0150 + code.len() as u16;
    code.extend([0x00, 0x18, 0xFE]);
    let mut gb = machine(BootProfile::Cgb, 0x80, &code);
    run_to(&mut gb, end);
    assert_eq!(gb.double_speed(), !from_double);
    gb.cpu.a
}

#[test]
fn div_starts_again_as_a_speed_switch_ends() {
    for from_double in [false, true] {
        for (wait, expected) in [(0x3C, 0), (0x3D, 1)] {
            let mut code = vec![];
            switch_speed(&mut code);
            code.extend(vec![0x00; wait]);
            code.extend([0xF0, 0x04]); // LDH A,(DIV)
            let div = read_after(&code, from_double);
            assert_eq!(div, expected, "double {from_double}, {wait} m-cycles");
        }
    }
}

#[test]
fn tima_counts_through_a_speed_switch() {
    // TAC, the m-cycles before and after the switch, and TIMA.
    let cases = [
        (4, 0, 252, 0x80),
        (4, 0, 253, 0x81),
        // The DIV reset makes TIMA count once the selected bit is high.
        (4, 110, 252, 0x80),
        (4, 110, 253, 0x81),
        (4, 111, 252, 0x81),
        (4, 111, 253, 0x82),
        (4, 237, 252, 0x81),
        (4, 239, 253, 0x82),
        (5, 3, 0, 0x04),
        (5, 3, 1, 0x05),
        (5, 4, 0, 0x05),
        (5, 4, 1, 0x06),
        (6, 6, 12, 0x01),
        (6, 6, 13, 0x02),
        (6, 7, 12, 0x02),
        (6, 7, 13, 0x03),
        (7, 14, 60, 0x00),
        (7, 14, 61, 0x01),
        (7, 15, 60, 0x01),
        (7, 15, 61, 0x02),
    ];
    for from_double in [false, true] {
        for (tac, before, after, expected) in cases {
            let mut code = vec![];
            // AGE's TIMER_RESTART_CLEAN.
            code.extend([0xAF, 0xE0, 0x07, 0xE0, 0x05, 0xE0, 0x0F, 0xE0, 0x04]);
            load(&mut code, 0x07, tac);
            code.extend(vec![0x00; before]);
            switch_speed(&mut code);
            code.extend(vec![0x00; after]);
            code.extend([0xF0, 0x05]); // LDH A,(TIMA)
            assert_eq!(
                read_after(&code, from_double),
                expected,
                "double {from_double}, TAC {tac}, {before} before, {after} after"
            );
        }
    }
}

#[test]
fn the_picture_moves_on_by_a_set_number_of_dots() {
    // AGE's `spsw-mode0` needs both of these: on a CPU CGB B, C and E, the
    // switch back to normal speed leaves the picture on an odd dot.
    let dots = |from_double: bool| {
        let mut code = vec![];
        load(&mut code, 0x40, 0x80);
        if from_double {
            switch_speed(&mut code);
        }
        switch_speed(&mut code);
        let after = 0x0150 + code.len() as u16;
        code.extend([0x00, 0x18, 0xFE]);
        let mut gb = machine(BootProfile::Cgb, 0x80, &code);
        let position = |gb: &GameBoyState| u32::from(gb.ppu.ly) * 456 + u32::from(gb.ppu.dot());
        let mut start = 0;
        while !(gb.cpu.pc == after + 1 && !gb.cpu.halt_mode) {
            gb.step_m_cycle();
            if gb.cpu.stopped {
                start = position(&gb); // the last STOP, as the CPU decodes it
            }
        }
        (position(&gb) + 70_224 - start) % 70_224
    };
    assert_eq!(dots(false), 0x1_000A, "to double speed");
    assert_eq!(dots(true), 0x2_0007 % 70_224, "to normal speed");
}
