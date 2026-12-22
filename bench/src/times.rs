// Copyright 2026 The encoding_rs-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times decoding and encoding of 200,000 characters of six kinds of text: English in UTF-8, Russian and Chinese in
// UTF-8, the same in UTF-16LE, French in windows-1252 both ways, and Japanese in Shift_JIS both ways. This file also
// compiles against the Rust crate `encoding_rs`, with which it compares: see README.md.

use encoding_rs::Encoding;
use std::hint::black_box;
use std::time::Instant;

const COUNT: usize = 200000;
const RUNS: usize = 21;

struct Random {
    state: u64,
}

impl Random {
    fn below(&mut self, end: u32) -> u32 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.state >> 32) * end as u64 >> 32) as u32
    }
}

// A character of a text of each kind.
fn character(kind: u32, random: &mut Random) -> char {
    let code = if kind == 0 {
        if random.below(6) == 0 { 0x20 } else { 0x61 + random.below(26) }
    } else if kind == 1 {
        let pick = random.below(10);
        if pick < 2 { 0x20 } else if pick < 6 { 0x430 + random.below(32) } else { 0x4E00 + random.below(0x5000) }
    } else if kind == 3 {
        let pick = random.below(10);
        if pick < 2 { 0x20 + random.below(0x5F) } else if pick < 9 { 0x3041 + random.below(0x53) } else { 0x4E00 + random.below(0x100) }
    } else {
        let pick = random.below(8);
        if pick == 0 { 0x20 } else if pick == 1 { [0xE9, 0xE8, 0xE0, 0xE7, 0xEA, 0x153, 0x20AC][random.below(7) as usize] } else { 0x61 + random.below(26) }
    };
    char::from_u32(code).unwrap_or(' ')
}

fn text_of(kind: u32) -> String {
    let mut random = Random { state: 20261223 };
    let mut text = String::new();
    let mut i = 0;
    while i < COUNT {
        text.push(character(kind, &mut random));
        i += 1;
    }
    text
}

fn utf16le(text: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    for c in text.chars() {
        let code = c as u32;
        bytes.push((code % 256) as u8);
        bytes.push((code / 256) as u8);
    }
    bytes
}

fn ns(total: u64, count: usize) -> String {
    let each = total * 1000 / count as u64;
    format!("{}.{:03}", each / 1000, each % 1000)
}

fn decoding(name: &str, label: &[u8], bytes: &[u8]) {
    let encoding = match Encoding::for_label(label) {
        Some(encoding) => encoding,
        None => return,
    };
    let mut best = u64::MAX;
    let mut length = 0;
    for _ in 0..RUNS {
        let start = Instant::now();
        let (text, errors) = encoding.decode_without_bom_handling(black_box(bytes));
        length = black_box(text.len()) + errors as usize;
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    println!("{:<22} {} ns a character ({} bytes in, {} out)", name, ns(best, COUNT), bytes.len(), length);
}

fn encoding(name: &str, label: &[u8], text: &str) {
    let encoding = match Encoding::for_label(label) {
        Some(encoding) => encoding,
        None => return,
    };
    let mut best = u64::MAX;
    let mut length = 0;
    for _ in 0..RUNS {
        let start = Instant::now();
        let (bytes, _, errors) = encoding.encode(black_box(text));
        length = black_box(bytes.len()) + errors as usize;
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    println!("{:<22} {} ns a character ({} bytes out)", name, ns(best, COUNT), length);
}

pub fn all() {
    let english = text_of(0);
    let mixed = text_of(1);
    let french = text_of(2);
    decoding("decode UTF-8 English", b"utf-8", english.as_bytes());
    decoding("decode UTF-8 mixed", b"utf-8", mixed.as_bytes());
    decoding("decode UTF-16LE mixed", b"utf-16le", &utf16le(&mixed));
    let windows = match Encoding::for_label(b"windows-1252") {
        Some(encoding) => encoding,
        None => return,
    };
    let (latin, _, _) = windows.encode(french.as_str());
    decoding("decode windows-1252", b"windows-1252", &latin);
    encoding("encode windows-1252", b"windows-1252", french.as_str());
    let japanese = text_of(3);
    let sjis = match Encoding::for_label(b"shift_jis") {
        Some(encoding) => encoding,
        None => return,
    };
    let (bytes, _, _) = sjis.encode(japanese.as_str());
    decoding("decode Shift_JIS", b"shift_jis", &bytes);
    encoding("encode Shift_JIS", b"shift_jis", japanese.as_str());
}
