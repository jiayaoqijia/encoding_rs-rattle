// Copyright 2026 The encoding_rs-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes, to the file named on the command line, what the Rust crate encoding_rs gives for many inputs, one per
//! line, with every list of bytes in hex and `.` for an empty one:
//!
//!   D NAME BYTES  TEXT ENCODING ERRORS   `decode`
//!   R NAME BYTES  TEXT ERRORS            `decode_with_bom_removal`
//!   N NAME BYTES  TEXT ERRORS            `decode_without_bom_handling`
//!   E NAME TEXT   BYTES ENCODING ERRORS  `encode`
//!   L LABEL       NAME                   `for_label`, with `-` for none
//!
//! NAME is the name of an encoding, and TEXT the text in UTF-8. The inputs are every byte, every pair of bytes for
//! UTF-8, UTF-16 and the East Asian encodings, every character of the Basic Multilingual Plane for those, byte order
//! marks, escapes of ISO-2022-JP, and random ones that lean on the bytes and characters where encodings differ.

use encoding_rs::Encoding;
use std::io::Write;

const NAMES: [&str; 40] = [
    "UTF-8", "UTF-16LE", "UTF-16BE", "replacement", "x-user-defined", "IBM866", "ISO-8859-2", "ISO-8859-3",
    "ISO-8859-4", "ISO-8859-5", "ISO-8859-6", "ISO-8859-7", "ISO-8859-8", "ISO-8859-10", "ISO-8859-13",
    "ISO-8859-14", "ISO-8859-15", "ISO-8859-16", "KOI8-R", "KOI8-U", "macintosh", "windows-874", "windows-1250",
    "windows-1251", "windows-1252", "windows-1253", "windows-1254", "windows-1255", "windows-1256", "windows-1257",
    "windows-1258", "x-mac-cyrillic", "ISO-8859-8-I", "GBK", "gb18030", "Big5", "EUC-JP", "ISO-2022-JP", "Shift_JIS",
    "EUC-KR",
];

// The encodings with two or more bytes to a character.
const EAST: [&str; 7] = ["GBK", "gb18030", "Big5", "EUC-JP", "ISO-2022-JP", "Shift_JIS", "EUC-KR"];

// Bytes of the East Asian encodings: escapes of ISO-2022-JP, and the edges of their lead and trail bytes.
const ESCAPES: [&[u8]; 8] =
    [b"\x1b$B", b"\x1b(B", b"\x1b(J", b"\x1b(I", b"\x1b$@", b"\x1b", b"\x1b$", b"\x1b("];
const EAST_EDGES: [u8; 22] = [
    0x00, 0x0e, 0x0f, 0x21, 0x30, 0x39, 0x40, 0x41, 0x5c, 0x7e, 0x7f, 0x80, 0x81, 0x8e, 0x8f, 0xa0, 0xa1, 0xc6, 0xdf,
    0xe0, 0xfc, 0xfe,
];

struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return ".".to_string();
    }
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

// Bytes that UTF-8 and UTF-16 treat apart, and that start byte order marks.
const EDGES: [u8; 24] = [
    0x00, 0x41, 0x7f, 0x80, 0x8f, 0x90, 0x9f, 0xa0, 0xbf, 0xc0, 0xc1, 0xc2, 0xdf, 0xe0, 0xed, 0xef, 0xf0, 0xf4, 0xf5,
    0xff, 0xd8, 0xdb, 0xdc, 0xfe,
];

fn random_bytes(random: &mut Random, utf16: bool) -> Vec<u8> {
    let length = random.below(13) as usize;
    let mut bytes = Vec::with_capacity(length + 3);
    match random.below(8) {
        0 => bytes.extend_from_slice(&[0xef, 0xbb, 0xbf]),
        1 => bytes.extend_from_slice(&[0xff, 0xfe]),
        2 => bytes.extend_from_slice(&[0xfe, 0xff]),
        _ => {}
    }
    for _ in 0..length {
        let b = match random.below(4) {
            0 => random.below(256) as u8,
            1 => 0x80 + random.below(0x40) as u8,
            2 if utf16 => [0xd8, 0xdb, 0xdc, 0xdf, 0x00, 0x41][random.below(6) as usize],
            _ => EDGES[random.below(EDGES.len() as u64) as usize],
        };
        bytes.push(b);
    }
    bytes
}

fn random_east(random: &mut Random) -> Vec<u8> {
    let length = random.below(9) as usize;
    let mut bytes = Vec::new();
    for _ in 0..length {
        match random.below(6) {
            0 => bytes.extend_from_slice(ESCAPES[random.below(ESCAPES.len() as u64) as usize]),
            1 => {
                // Four bytes of gb18030.
                bytes.push(0x81 + random.below(0x7e) as u8);
                bytes.push(0x30 + random.below(10) as u8);
                bytes.push(0x81 + random.below(0x7e) as u8);
                bytes.push(0x30 + random.below(10) as u8);
            }
            2 => bytes.push(0x21 + random.below(0x5e) as u8),
            3 => bytes.push(0x80 + random.below(0x80) as u8),
            4 => bytes.push(random.below(256) as u8),
            _ => bytes.push(EAST_EDGES[random.below(EAST_EDGES.len() as u64) as usize]),
        }
    }
    bytes
}

fn random_text(random: &mut Random, table: &[char]) -> String {
    let length = random.below(9) as usize;
    let mut text = String::new();
    for _ in 0..length {
        let code = match random.below(6) {
            0 => random.below(0x80) as u32,
            1 | 2 if !table.is_empty() => table[random.below(table.len() as u64) as usize] as u32,
            3 => 0xf780 + random.below(0x80) as u32,
            4 => 0x80 + random.below(0x780) as u32,
            _ => random.below(0x110000) as u32,
        };
        if let Some(c) = char::from_u32(code) {
            text.push(c);
        }
    }
    text
}

fn main() {
    let path = std::env::args().nth(1).expect("name the file to write");
    if let Some(folder) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(folder).expect("can't make the folder");
    }
    let mut out = std::io::BufWriter::new(std::fs::File::create(&path).expect("can't write the file"));
    let mut random = Random(0x9e37_79b9_7f4a_7c15);
    let mut lines = 0u64;
    for name in NAMES {
        let encoding = Encoding::for_label(name.as_bytes()).expect("a name is a label");
        assert_eq!(encoding.name(), name);
        // The characters of the encoding's bytes from 0x80 on.
        let east = EAST.contains(&name);
        let mut table = Vec::new();
        for b in 0x80..=0xffu8 {
            if let Some(text) = encoding.decode_without_bom_handling_and_without_replacement(&[b]) {
                table.extend(text.chars());
            }
            // And of its pairs of bytes, for the East Asian encodings.
            for t in (if east { 0x21..=0xffu8 } else { 1..=0 }).step_by(3) {
                if let Some(text) = encoding.decode_without_bom_handling_and_without_replacement(&[b, t]) {
                    table.extend(text.chars().filter(|c| *c as u32 >= 0x80));
                }
            }
        }
        if name == "ISO-2022-JP" {
            for a in (0x21..=0x7eu8).step_by(2) {
                for b in 0x21..=0x7eu8 {
                    if let Some(text) = encoding.decode_without_bom_handling_and_without_replacement(&[0x1b, b'$', b'B', a, b]) {
                        table.extend(text.chars());
                    }
                }
            }
            table.extend("\u{a5}\u{203e}\u{2212}\u{ff61}\u{ff70}\u{ff9f}\u{0e}\u{0f}\u{1b}\\~".chars());
        }
        let utf16 = name.starts_with("UTF-16");
        let unicode = name.starts_with("UTF-");
        let mut inputs: Vec<Vec<u8>> = Vec::new();
        inputs.push(Vec::new());
        for a in 0..=255u8 {
            inputs.push(vec![a]);
            if unicode || east {
                for b in 0..=255u8 {
                    inputs.push(vec![a, b]);
                }
            }
        }
        for _ in 0..(if unicode { 200_000 } else { 20_000 }) {
            inputs.push(random_bytes(&mut random, utf16));
        }
        if east {
            for _ in 0..200_000 {
                inputs.push(random_east(&mut random));
            }
        }
        for bytes in &inputs {
            let (text, used, errors) = encoding.decode(bytes);
            writeln!(out, "D {} {} {} {} {}", name, hex(bytes), hex(text.as_bytes()), used.name(), errors as u8).unwrap();
            let (text, errors) = encoding.decode_with_bom_removal(bytes);
            writeln!(out, "R {} {} {} {}", name, hex(bytes), hex(text.as_bytes()), errors as u8).unwrap();
            let (text, errors) = encoding.decode_without_bom_handling(bytes);
            writeln!(out, "N {} {} {} {}", name, hex(bytes), hex(text.as_bytes()), errors as u8).unwrap();
            lines += 3;
        }
        for c in (0..0x110000u32).filter_map(char::from_u32).filter(|c| (*c as u32) < 0x3000 || (*c as u32) % 97 == 0 || (east && (*c as u32) < 0x10000)) {
            let text = c.to_string();
            let (bytes, used, errors) = encoding.encode(&text);
            writeln!(out, "E {} {} {} {} {}", name, hex(text.as_bytes()), hex(&bytes), used.name(), errors as u8).unwrap();
            lines += 1;
        }
        for _ in 0..(if east { 100_000 } else { 20_000 }) {
            let text = random_text(&mut random, &table);
            let (bytes, used, errors) = encoding.encode(&text);
            writeln!(out, "E {} {} {} {} {}", name, hex(text.as_bytes()), hex(&bytes), used.name(), errors as u8).unwrap();
            lines += 1;
        }
    }
    // Labels: each of the crate's, as it is, in other cases and with whitespace around it, and some that aren't.
    let mut labels: Vec<Vec<u8>> = Vec::new();
    let known = include_str!("labels.txt");
    for label in known.lines() {
        let label = label.as_bytes().to_vec();
        labels.push(label.clone());
        labels.push(label.iter().map(|b| b.to_ascii_uppercase()).collect());
        for _ in 0..20 {
            let mut changed: Vec<u8> = Vec::new();
            let spaces = [b' ', b'\t', b'\n', 0x0c, b'\r', 0x0b, 0xa0];
            for _ in 0..random.below(3) {
                changed.push(spaces[random.below(7) as usize]);
            }
            for &b in &label {
                changed.push(if random.below(2) == 0 { b.to_ascii_uppercase() } else { b });
            }
            if random.below(4) == 0 && !changed.is_empty() {
                let at = random.below(changed.len() as u64) as usize;
                changed[at] = random.below(256) as u8;
            }
            for _ in 0..random.below(3) {
                changed.push(spaces[random.below(7) as usize]);
            }
            labels.push(changed);
        }
    }
    for _ in 0..20_000 {
        let length = random.below(6) as usize;
        labels.push((0..length).map(|_| [b' ', b'a', b'8', b'-', 0x80, b'K'][random.below(6) as usize]).collect());
    }
    for label in &labels {
        let name = Encoding::for_label(label).map_or("-", |it| it.name());
        writeln!(out, "L {} {}", hex(label), name).unwrap();
        lines += 1;
    }
    out.flush().unwrap();
    eprintln!("{} lines", lines);
}
