//! `run_frame` lets the CPU run ahead of the timer, the serial port, the APU
//! and the PPU. These race it against stepping every M-cycle, with random
//! programs that keep disturbing all of them.

#![allow(clippy::unwrap_used)]

use super::*;

const FRAMES: u32 = 24;
/// Where interrupt handlers count themselves.
const INTERRUPTS: usize = 0x70;
/// Set if a program ever reaches a restart vector or runs off its end.
const CRASHED: usize = 0x71;
const DMA_ROUTINE: u8 = 0x80;

/// A small generator, so each seed always writes the same program.
struct Random(u32);

impl Random {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }

    fn byte(&mut self) -> u8 {
        (self.next() >> 11) as u8
    }

    fn pick(&mut self, from: &[u8]) -> u8 {
        from[self.next() as usize % from.len()]
    }
}

/// The frame loop with no running ahead.
fn step_frame(gb: &mut GameBoyState) -> (u32, bool) {
    let mut dots = 0;
    loop {
        dots += if gb.double_speed() { 2 } else { 4 };
        gb.step_m_cycle();
        let completed = gb.ppu.consume_frame_ready();
        if completed || dots >= 120_000 {
            return (dots, completed);
        }
    }
}

/// Everything the APU has played since last time.
fn sound(gb: &mut GameBoyState) -> Vec<f32> {
    let mut samples = vec![0.0; 16_384];
    let count = gb.drain_audio(&mut samples);
    samples.truncate(count);
    samples
}

fn write_io(code: &mut Vec<u8>, register: u8, value: u8) {
    code.extend([0x3E, value, 0xE0, register]); // LD A,n; LDH (n),A
}

/// A few instructions that do one thing to the machine.
fn append_block(code: &mut Vec<u8>, random: &mut Random, color: bool) {
    let value = random.byte();
    match random.next() % if color { 20 } else { 18 } {
        0 => write_io(code, random.pick(&[0x04, 0x05, 0x06]), value),
        1 => write_io(code, 0x07, value | 4),
        2 => {
            write_io(code, 0x01, value);
            write_io(code, 0x02, random.pick(&[0x80, 0x81, 0x83, 0x01]));
        }
        3 => write_io(code, 0x0F, value & 0x1F),
        4 => write_io(code, 0x41, value & 0x78),
        5 => write_io(code, 0x45, value % 154),
        6 => write_io(code, random.pick(&[0x42, 0x43, 0x47, 0x4A, 0x4B]), value),
        // The LCD goes off now and then, and comes back on a later pass.
        7 => {
            let on = if value & 0x0C == 0 { 0 } else { 0x80 };
            write_io(code, 0x40, (value & 0x7F) | on);
        }
        8 | 9 => write_io(code, 0x10 + value % 0x30, random.byte()),
        10 => code.extend([0x76, 0x00]), // HALT
        11 => {
            // Read a register back into work RAM.
            let register = random.pick(&[
                0x04, 0x05, 0x0F, 0x0F, 0x41, 0x41, 0x44, 0x26, 0x30, 0x02, 0x00,
            ]);
            code.extend([0xF0, register, 0x22, 0xCB, 0xAC]); // ...; LD (HL+),A; RES 5,H
        }
        12 => {
            // Write video or object memory, whatever the PPU is doing.
            let high = random.pick(&[0x80, 0x88, 0x98, 0x9C, 0xFE]);
            code.extend([
                0x11,
                value % 0xA0,
                high,
                0x3E,
                random.byte(),
                0x12,
                0x13,
                0x1A,
            ]);
        }
        // Object DMA, with interrupts off: their handlers are in ROM.
        13 => code.extend([0xF3, 0x3E, 0xC1 + value % 8, 0xCD, DMA_ROUTINE, 0xFF, 0xFB]),
        // Wait: LD B,n; DEC B; JR NZ.
        14 | 15 => code.extend([0x06, value.max(1), 0x05, 0x20, 0xFD]),
        // The CPU's address unit alone disturbs object memory: INC DE.
        16 if !color => {
            code.extend([0x11, value % 0xA0, 0xFE]);
            code.extend([0x13; 12]);
        }
        // STOP until a button is pressed.
        17 if !color => code.extend(if value < 32 { [0x10, 0x00] } else { [0x00; 2] }),
        16 => {
            write_io(code, 0x4F, value & 1);
            write_io(code, 0x70, value >> 5);
            write_io(code, 0x68 + (value & 2), 0x80 | random.byte());
            write_io(code, 0x69 + (value & 2), random.byte());
        }
        17 | 18 => {
            write_io(code, 0x51, 0xC0 + value % 16);
            write_io(code, 0x52, random.byte());
            write_io(code, 0x53, random.byte());
            write_io(code, 0x54, random.byte());
            write_io(code, 0x55, (value & 0x80) | (random.byte() & 7));
        }
        _ => {
            // Change speed. With no button read, STOP can't stick.
            write_io(code, 0x00, 0x30);
            write_io(code, 0x4D, 1);
            code.extend([0x10, 0x00]);
            write_io(code, 0x00, 0x00);
        }
    }
}

fn program(seed: u32, color: bool) -> Vec<u8> {
    let mut random = Random(seed.wrapping_mul(0x9E37_79B9) | 1);
    let mut rom = vec![0x00; 0x8000];
    let trap = [0x3E, 0x01, 0xE0, 0x80 + CRASHED as u8, 0x18, 0xFE];
    for vector in (0..0x40).step_by(8) {
        rom[vector..vector + trap.len()].copy_from_slice(&trap);
    }
    for vector in (0x40..=0x60).step_by(8) {
        rom[vector..vector + 3].copy_from_slice(&[0xC3, 0x70, 0x00]);
    }
    // PUSH AF; count it; sometimes scroll; POP AF; RETI.
    let scroll = random.pick(&[0x42, 0x43, 0x45, 0x7E]);
    rom[0x70..0x7C].copy_from_slice(&[
        0xF5, 0xF0, 0xF0, 0x3C, 0xE0, 0xF0, 0xE0, scroll, 0x00, 0xF1, 0xD9, 0x00,
    ]);
    rom[0x100..0x104].copy_from_slice(&[0x00, 0xC3, 0x50, 0x01]);
    rom[0x143] = if color { 0xC0 } else { 0 };

    let mut code = vec![0xF3, 0x31, 0xEE, 0xFF, 0x21, 0x00, 0xC0];
    // LDH ($46),A; LD B,$28; DEC B; JR NZ; RET.
    for (offset, byte) in [0xE0, 0x46, 0x06, 0x28, 0x05, 0x20, 0xFD, 0xC9]
        .into_iter()
        .enumerate()
    {
        write_io(&mut code, DMA_ROUTINE + offset as u8, byte);
    }
    write_io(&mut code, 0xFF, 0x1F);
    write_io(&mut code, 0x0F, 0);
    write_io(&mut code, 0x26, 0x80);
    write_io(&mut code, 0x07, 0x05);
    write_io(&mut code, 0x00, 0x00);
    code.push(0xFB); // EI
    let start = 0x150 + code.len() as u16;
    for _ in 0..random.next() % 90 + 6 {
        append_block(&mut code, &mut random, color);
    }
    // The LCD on again, then round once more.
    write_io(&mut code, 0x40, 0x80 | random.byte());
    code.push(0xC3);
    code.extend(start.to_le_bytes());
    code.extend(trap);
    rom[0x150..0x150 + code.len()].copy_from_slice(&code);
    rom[0x14D] = rom[0x134..=0x14C]
        .iter()
        .fold(0, |sum: u8, byte| sum.wrapping_sub(*byte).wrapping_sub(1));
    rom
}

fn race(profile: BootProfile, seeds: std::ops::Range<u32>) {
    let color = profile.is_cgb();
    let mut interrupts = 0;
    let mut frames = 0;
    for seed in seeds {
        let (_, mut ahead) =
            GameBoyState::from_rom_with_boot_profile(program(seed, color), profile).unwrap();
        let mut random = Random(seed + 1);
        ahead.oam = std::array::from_fn(|_| random.byte());
        let mut stepped = ahead.clone();
        let mut counted = 0;
        for frame in 0..FRAMES {
            let button = match random.next() % 4 {
                0 => JoypadButton::A,
                1 => JoypadButton::Start,
                2 => JoypadButton::Left,
                _ => JoypadButton::Down,
            };
            let pressed = random.next() % 3 == 0;
            ahead.set_button(button, pressed);
            stepped.set_button(button, pressed);
            let outcome = ahead.run_frame_dots_bounded();
            assert_eq!(
                outcome,
                step_frame(&mut stepped),
                "{profile:?} program {seed}, frame {frame}: length"
            );
            assert!(
                postcard::to_allocvec(&ahead).unwrap() == postcard::to_allocvec(&stepped).unwrap(),
                "{profile:?} program {seed}, frame {frame}: the machines differ"
            );
            assert!(
                sound(&mut ahead) == sound(&mut stepped),
                "{profile:?} program {seed}, frame {frame}: the sound differs"
            );
            assert_eq!(ahead.hram[CRASHED], 0, "program {seed} crashed");
            interrupts += u32::from(ahead.hram[INTERRUPTS].wrapping_sub(counted));
            counted = ahead.hram[INTERRUPTS];
            frames += u32::from(outcome.1);
        }
    }
    assert!(interrupts > 2_000, "only {interrupts} interrupts");
    assert!(frames > 400, "only {frames} whole frames");
}

#[test]
fn a_game_boy_runs_the_same_ahead_or_in_step() {
    race(BootProfile::DmgAbc, 0..40);
}

#[test]
fn a_game_boy_color_runs_the_same_ahead_or_in_step() {
    race(BootProfile::Cgb, 100..160);
}
