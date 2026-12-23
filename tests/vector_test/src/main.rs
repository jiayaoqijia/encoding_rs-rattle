// Copyright 2026 The encoding_rs-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and checks each line of it against the proved
// library. The first lines of tests/oracle say what is in it.

use encoding_rs::Encoding;

fn digit(d: u8) -> u8 {
    if d >= b'0' && d <= b'9' {
        d - b'0'
    } else {
        d - b'a' + 10
    }
}

// The bytes written in hex, or `.` for none.
fn unhex(field: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::new();
    if field.len() == 1 && field[0] == b'.' {
        return bytes;
    }
    let mut i = 0;
    while i + 1 < field.len() {
        bytes.push(digit(field[i]) * 16 + digit(field[i + 1]));
        i += 2;
    }
    bytes
}

fn same(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

// The fields of a line, split at spaces.
fn fields(line: &[u8]) -> Vec<Vec<u8>> {
    let mut all = Vec::new();
    let mut field = Vec::new();
    for &b in line {
        if b == b' ' {
            all.push(field);
            field = Vec::new();
        } else {
            field.push(b);
        }
    }
    all.push(field);
    all
}

fn flag(field: &[u8]) -> bool {
    field.len() == 1 && field[0] == b'1'
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(error) => {
            println!("can't read {}: {}", path, error);
            std::process::exit(2);
        }
    };
    let (mut decoded, mut encoded, mut labels, mut failed) = (0u64, 0u64, 0u64, 0u64);
    let mut streamed = 0u64;
    let mut start = 0;
    while start < data.len() {
        let mut end = start;
        while end < data.len() && data[end] != b'\n' {
            end += 1;
        }
        let line_start = start;
        let parts = fields(&data[start..end]);
        start = end + 1;
        let kind = parts[0][0];
        let good = if kind == b'L' {
            labels += 1;
            let label = unhex(&parts[1]);
            match Encoding::for_label(&label) {
                Some(encoding) => same(encoding.name().as_bytes(), &parts[2]),
                None => {
                    parts[2].len() == 1 && parts[2][0] == b'-'
                }
            }
        } else {
            let encoding = match Encoding::for_label(&parts[1]) {
                Some(encoding) => encoding,
                None => {
                    println!("not an encoding: {}", String::from_utf8_lossy(&parts[1]));
                    std::process::exit(1);
                }
            };
            let input = unhex(&parts[2]);
            let output = unhex(&parts[3]);
            if kind == b'D' {
                decoded += 1;
                let (text, used, errors) = encoding.decode(&input);
                same(text.as_bytes(), &output) && same(used.name().as_bytes(), &parts[4]) && errors == flag(&parts[5])
            } else if kind == b'R' {
                decoded += 1;
                let (text, errors) = encoding.decode_with_bom_removal(&input);
                same(text.as_bytes(), &output) && errors == flag(&parts[4])
            } else if kind == b'N' {
                decoded += 1;
                let (text, errors) = encoding.decode_without_bom_handling(&input);
                let whole = same(text.as_bytes(), &output) && errors == flag(&parts[4]);
                // The same input in three pieces, through a decoder.
                let mut decoder = encoding.new_decoder_without_bom_handling();
                let mut pieced = String::new();
                let mut pieced_errors = false;
                let (a, b) = (input.len() / 3, 2 * input.len() / 3);
                let pieces: [(&[u8], bool); 3] = [(&input[..a], false), (&input[a..b], false), (&input[b..], true)];
                for (piece, last) in pieces {
                    let (_, read, error) = decoder.decode_to_string(piece, &mut pieced, last);
                    pieced_errors = pieced_errors || error;
                    if read != piece.len() {
                        pieced_errors = !errors;
                    }
                }
                streamed += 1;
                whole && same(pieced.as_bytes(), &output) && pieced_errors == errors
            } else {
                encoded += 1;
                let text = match String::from_utf8(input) {
                    Ok(text) => text,
                    Err(_) => {
                        println!("a text that isn't UTF-8");
                        std::process::exit(1);
                    }
                };
                let (bytes, used, errors) = encoding.encode(&text);
                let whole = same(&bytes, &output) && same(used.name().as_bytes(), &parts[4]) && errors == flag(&parts[5]);
                // The same text in pieces cut at the start of each character from the middle on, through an encoder.
                let mut encoder = encoding.new_encoder();
                let mut pieced = Vec::new();
                let mut pieced_errors = false;
                let raw = text.as_bytes();
                let mut cut = raw.len() / 2;
                while cut < raw.len() && raw[cut] & 0xC0 == 0x80 {
                    cut += 1;
                }
                let (head, tail) = text.split_at(cut);
                let (_, _, error) = encoder.encode_from_utf8_to_vec(head, &mut pieced, false);
                pieced_errors = pieced_errors || error;
                let (_, _, error) = encoder.encode_from_utf8_to_vec(tail, &mut pieced, true);
                pieced_errors = pieced_errors || error;
                streamed += 1;
                whole && same(&pieced, &output) && pieced_errors == errors && encoder.encoding().name() == used.name()
            }
        };
        if !good {
            failed += 1;
            if failed <= 10 {
                println!("differs: {}", String::from_utf8_lossy(&data[line_start..end]));
            }
        }
    }
    println!("{} decodings, {} encodings, {} labels, {} also in pieces", decoded, encoded, labels, streamed);
    println!("{} differ from the Rust crate", failed);
    if failed > 0 {
        std::process::exit(1);
    }
}
