// Copyright 2026 The encoding_rs-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes the WHATWG indexes that the Rust crate encoding_rs decodes with, read back from the crate itself: for each
//! pointer of an index, the bytes of that pointer are decoded, and the character is the entry (0 for none). One line
//! for each index, `NAME COUNT` and then the entries in hex. `tools/generate.py` makes the tables from them.
//!
//!   cargo run --release --manifest-path tests/oracle/Cargo.toml --bin indexes -- FILE

use encoding_rs::{Encoding, BIG5, EUC_JP, EUC_KR, GB18030, ISO_2022_JP, SHIFT_JIS};
use std::io::Write;

// The one character that the bytes decode to, without an error, or 0.
fn one(encoding: &'static Encoding, bytes: &[u8]) -> u32 {
    let (text, errors) = encoding.decode_without_bom_handling(bytes);
    let mut chars = text.chars();
    match (chars.next(), chars.next(), errors) {
        (Some(c), None, false) => c as u32,
        _ => 0,
    }
}

fn write(out: &mut impl Write, name: &str, entries: &[u32]) {
    let items: Vec<String> = entries.iter().map(|it| format!("{:x}", it)).collect();
    writeln!(out, "{} {} {}", name, entries.len(), items.join(" ")).unwrap();
}

fn main() {
    let path = std::env::args().nth(1).expect("a file to write");
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());

    // index EUC-KR: 125 leads from 0x81, 190 trails from 0x41.
    let mut euc_kr = vec![0; 23750];
    for (p, entry) in euc_kr.iter_mut().enumerate() {
        *entry = one(EUC_KR, &[0x81 + (p / 190) as u8, 0x41 + (p % 190) as u8]);
    }
    write(&mut out, "euc_kr", &euc_kr);

    // index gb18030: 126 leads from 0x81, 190 trails from 0x40 without 0x7F.
    let mut gb18030 = vec![0; 23940];
    for (p, entry) in gb18030.iter_mut().enumerate() {
        let trail = (p % 190) as u8;
        *entry = one(GB18030, &[0x81 + (p / 190) as u8, if trail < 0x3F { 0x40 + trail } else { 0x41 + trail }]);
    }
    write(&mut out, "gb18030", &gb18030);

    // The four-byte pointers of gb18030 below 39420, which the ranges give.
    let mut four = vec![0; 39420];
    for (p, entry) in four.iter_mut().enumerate() {
        let bytes = [
            0x81 + (p / 12600) as u8,
            0x30 + (p / 1260 % 10) as u8,
            0x81 + (p / 10 % 126) as u8,
            0x30 + (p % 10) as u8,
        ];
        *entry = one(GB18030, &bytes);
    }
    write(&mut out, "gb18030_four", &four);

    // index Big5: 126 leads from 0x81, 157 trails from 0x40 without 0x7F to 0xA0.
    let mut big5 = vec![0; 19782];
    for (p, entry) in big5.iter_mut().enumerate() {
        let trail = (p % 157) as u8;
        *entry = one(BIG5, &[0x81 + (p / 157) as u8, if trail < 0x3F { 0x40 + trail } else { 0x62 + trail }]);
    }
    write(&mut out, "big5", &big5);

    // index jis0208, through Shift_JIS: leads 0x81 to 0x9F and 0xE0 to 0xFC, 188 trails from 0x40 without 0x7F. The
    // pointers from 8836 to 10715 are user-defined characters of Shift_JIS, and not in the index.
    let mut jis0208 = vec![0; 11280];
    for (p, entry) in jis0208.iter_mut().enumerate() {
        if (8836..=10715).contains(&p) {
            continue;
        }
        let (lead, trail) = ((p / 188) as u8, (p % 188) as u8);
        let lead = if lead < 0x1F { 0x81 + lead } else { 0xC1 + lead };
        *entry = one(SHIFT_JIS, &[lead, if trail < 0x3F { 0x40 + trail } else { 0x41 + trail }]);
    }
    write(&mut out, "jis0208", &jis0208);

    // index jis0212, through EUC-JP: 0x8F, then 94 leads and 94 trails from 0xA1.
    let mut jis0212 = vec![0; 8836];
    for (p, entry) in jis0212.iter_mut().enumerate() {
        *entry = one(EUC_JP, &[0x8F, 0xA1 + (p / 94) as u8, 0xA1 + (p % 94) as u8]);
    }
    write(&mut out, "jis0212", &jis0212);

    // index ISO-2022-JP katakana: what each half-width katakana becomes in ISO-2022-JP.
    let mut katakana = vec![0; 63];
    for (i, entry) in katakana.iter_mut().enumerate() {
        let c = char::from_u32(0xFF61 + i as u32).unwrap().to_string();
        let (bytes, _, _) = ISO_2022_JP.encode(&c);
        *entry = one(ISO_2022_JP, &bytes);
    }
    write(&mut out, "katakana", &katakana);
}
