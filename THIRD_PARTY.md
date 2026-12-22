# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `encoding_rs`

By Henri Sivonen, copyright Mozilla Foundation, under the [Apache-2.0](licenses/encoding_rs/LICENSE-APACHE) or
[MIT](licenses/encoding_rs/LICENSE-MIT) license, as you choose; its notice is in
[`licenses/encoding_rs/COPYRIGHT`](licenses/encoding_rs/COPYRIGHT).

| Files | Follow |
|:--|:--|
| `encoding_rs/src/lib.rt` | The interface of version 0.8.44, in its `src/lib.rs`, with the names of its functions and constants. The code is new |
| `encoding_rs/src/encodings.rt` | The names of the encodings and their constants, from its `src/lib.rs` |
| `encoding_rs/specs/Lib.antt` | The decoders and encoders that the crate implements, written as a definition from the Encoding Standard |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. `tests/oracle/src/bin/indexes.rs` writes the
East Asian indexes by decoding each pointer's bytes with the crate. `tests/oracle/src/labels.txt` is the
list of labels in the crate's `src/lib.rs`.

## The WHATWG Encoding Standard

Copyright WHATWG (Apple, Google, Mozilla, Microsoft). The crate's tables in `src/data.rs` are made from the indexes of
the standard, which are under the BSD 3-Clause license, in
[`licenses/encoding_rs/LICENSE-WHATWG`](licenses/encoding_rs/LICENSE-WHATWG).

| Files | Have |
|:--|:--|
| `encoding_rs/specs/Data.antt` | The 28 tables of single-byte encodings, the indexes of the East Asian encodings (EUC-KR, gb18030 with its ranges, Big5, jis0208, jis0212 and the katakana of ISO-2022-JP), the reverse tables that `tools/generate.py` derives from those indexes, and the labels, as the crate has them |
| `encoding_rs/src/tables.rt` | The same data, packed |

These two files are under the GPL-3.0 and the BSD 3-Clause license, as their SPDX lines say. A program that contains
the tables contains that data.

## The random numbers of the benchmark

`bench/src/times.rs`, from [unicode-ident-rattle](https://github.com/jiayaoqijia/unicode-ident-rattle), has a linear
congruential generator with the multiplier and the increment that Donald Knuth gives for MMIX. `tests/oracle` has a
xorshift generator of George Marsaglia.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
