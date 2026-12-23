<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">encoding_rs-rattle</h1>

<p align="center">
  <strong>The text encodings of the web, decoded and encoded as the Encoding Standard says, with proofs</strong>
  <br />
  The Rust crate <a href="https://github.com/hsivonen/encoding_rs"><code>encoding_rs</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20encoding__rs%200.8.44-12.9M%20cases-blue" alt="tested against encoding_rs 0.8.44: 12.9M cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/hsivonen/encoding_rs"><img src="https://img.shields.io/badge/port%20of-encoding__rs-dea584?logo=rust&amp;logoColor=white" alt="port of: encoding_rs" /></a>
  <img src="https://img.shields.io/badge/encodings-40%20of%2040-brightgreen" alt="encodings: 40 of 40" />
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!NOTE]
> All 40 encodings are here: UTF-8, UTF-16LE, UTF-16BE, replacement, x-user-defined, the 28 single-byte encodings, and
> Shift_JIS, EUC-JP, ISO-2022-JP, EUC-KR, GBK, gb18030 and Big5. The functions give a `String` or a `Vec<u8>`, not a
> `Cow`. The `Decoder` and `Encoder` take their input in pieces, but each call reads all of its piece and lets the
> output grow, so it never stops for a full buffer. They go byte by byte and character by character,
> without the fast ways of `decode` and `encode`, so they are slower. A `Decoder` that looks for a byte order mark itself
> (`new_decoder`) is missing.

A web page, an e-mail or an old file says which encoding its bytes are in, by a label such as `latin1` or
`Shift_JIS`. The [Encoding Standard](https://encoding.spec.whatwg.org) of WHATWG says which encoding each of 228 labels
names, how each encoding turns bytes into text, and what to do with bytes that are not valid. Browsers follow it, and
Firefox does so with the Rust crate `encoding_rs`. This library answers as `encoding_rs` 0.8.44 does for all 40 of its
encodings. What `decode`, `encode` and `for_label` give is proved to be what a definition says, which follows the
standard's own steps: the UTF-8 decoder with its bounds on the second byte, the UTF-16 decoder with its lead
surrogate, the tables of the single-byte encodings, the decoders and encoders of the East Asian encodings with their
indexes, the states of ISO-2022-JP and the four-byte ranges of gb18030, the byte order marks, and the numeric character
references of HTML for characters that an encoding doesn't have.

```rust
use encoding_rs::Encoding;

let latin = Encoding::for_label(b" Latin1 ").unwrap();          // windows-1252, as the standard says
let (text, used, errors) = latin.decode(b"caf\xe9 \x80");        // "café €", windows-1252, false
let (text, _, errors) = encoding_rs::UTF_8.decode(b"\xef\xbb\xbfbad \xff");   // "bad \u{FFFD}", true
let (bytes, used, errors) = latin.encode("5 € and ☃");          // b"5 \x80 and &#9731;", windows-1252, true
let sjis = Encoding::for_label(b"shift_jis").unwrap();
let (text, _, errors) = sjis.decode(b"\x93\xfa\x96\x7b");          // "日本", false
```

| Claim | Basis |
|:--|:--|
| `decode`, `decode_with_bom_removal` and `decode_without_bom_handling` give the text and the error flag that the [definition](#formal-verification) says, for every encoding and every list of bytes | **Proved**, with no exception |
| `encode` gives the bytes, the encoding and the error flag that the definition says, for every encoding and every text | **Proved**, with no exception |
| `for_label` gives the encoding of the definition's list of labels, after trimming whitespace and lowering ASCII letters | **Proved**, with no exception |
| `name` and `output_encoding` give what the definition says | **Proved** |
| The tables of the 28 single-byte encodings, the indexes of the East Asian ones and the 228 labels are those of the crate | [**Generated**](#the-definition-is-data) from the crate, and not proved |
| The definition's decoders are the standard's | **Read** against it step by step, and **tested** |
| All of it gives the same results as the Rust crate | **Tested**, on 10,216,920 decodings, 2,659,744 encodings and 25,016 labels |
| UTF-16LE and windows-1252 decode in under 1.5 times the Rust crate's time, English UTF-8 and Shift_JIS in about 3 times, and Russian and Chinese UTF-8 in about 9 times; windows-1252 encodes in 2.4 times, and Shift_JIS in under half the Rust crate's time | **Measured**, on one machine |

## Features

- **Proved for every input**: the decoders of UTF-8, UTF-16LE, UTF-16BE, replacement and x-user-defined, of the 28
  single-byte encodings, and of Shift_JIS, EUC-JP, ISO-2022-JP, EUC-KR, GBK, gb18030 and Big5, with the standard's
  handling of errors: one U+FFFD for each maximal bad sequence of UTF-8, for each lone surrogate or odd byte of
  UTF-16, and for each bad pair, escape or four-byte sequence of the East Asian encodings, with an ASCII byte after a
  bad lead byte read again.
- **Byte order marks**, as the crate's three ways of decoding treat them.
- **Input in pieces**: a `Decoder` and an `Encoder` keep what a piece leaves unfinished, such as half of a UTF-8
  sequence, a lead byte or the state of ISO-2022-JP, and the proof shows that any cut of an input into pieces gives
  what the whole input gives.
- **Encoding into any of them**, with `&#NNNN;` for a character that the encoding doesn't have, UTF-8 for UTF-16
  and replacement, and the escapes of ISO-2022-JP, as the standard says.
- **Labels** with whitespace around them and ASCII letters in either case.
- **No `unsafe`.** Each index into a table is proved to be in it.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/encoding_rs-rattle.git
cd encoding_rs-rattle
bazel build //...
bazel run //example

# Write what the Rust crate decodes and encodes for 12.9 million inputs, and compare them with the proved program's
cargo run --release --manifest-path tests/oracle/Cargo.toml -- $PWD/tests/vectors/all.txt
bazel run //tests/vector_test -- $PWD/tests/vectors/all.txt
```

The first build also checks the proofs of Rattle's standard library, which took about a quarter of an hour on 8 cores.
This library's own proofs take a few minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "encoding_rs_rattle")
local_path_override(module_name = "encoding_rs_rattle", path = "../encoding_rs-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@encoding_rs_rattle//encoding_rs",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on the
definition in [`encoding_rs/specs/Lib.antt`](encoding_rs/specs/Lib.antt), with the tables in
[`Data.antt`](encoding_rs/specs/Data.antt). A text is the list of its characters' numbers, and bytes are a list of
numbers too. This is part of it:

```
decode_without_bom encoding bytes =
    cond (eqb encoding UTF_8) (decode_utf8 bytes)
    (cond (eqb encoding UTF_16LE) (decode_utf16 false bytes)
    (cond (eqb encoding UTF_16BE) (decode_utf16 true bytes)
    (cond (eqb encoding REPLACEMENT) (decode_replacement bytes)
    (cond (eqb encoding X_USER_DEFINED) (decode_user_defined bytes)
    (cond (ltb encoding singles_end) (decode_single encoding bytes)
    (cond (ltb encoding encodings) (decode_east encoding bytes) ([], false)))))))

-- UTF-8: the bytes still needed, those seen, the bounds of the next, and the code point so far
utf8_step (needed, seen, low, high, code) b =
    cond (eqb needed 0) (utf8_start b)
      (cond (ltb b low || ltb high b)
        (let again = utf8_start b in (FFFD ∷ again.0, true, again.2))
        (cond (eqb (seen + 1) needed) ([ scalar_or_fffd (code * 64 + (b - 0x80)) ], false, fresh)
          ([], false, (needed, seen + 1, 0x80, 0xBF, code * 64 + (b - 0x80)))))

decode encoding bytes =
    elim (bom bytes) [
      | None ↦ (decode_without_bom encoding bytes, encoding)
      | Some found ↦ (decode_without_bom found.0 (drop found.1 bytes), found.0)
    ]

encode_single_char encoding c =
    cond (ltb c 0x80) ([ c ], false)
      (elim (search_from encoding c 0 128) [ None ↦ (reference c, true) | Some i ↦ ([ 0x80 + i ], false) ])

for_label label = find_label (map lower (trim label)) labels
```

`utf8_step` is the standard's UTF-8 decoder, one byte at a time: a byte out of bounds ends the character with U+FFFD
and is read again as the start of the next. `scalar_or_fffd` is there because the code makes a `char`; the decoder
never makes a surrogate or a number past U+10FFFF, and the proof shows that the code agrees with it either way. The
UTF-16 decoder is the same kind of definition, over pairs of bytes and a lead surrogate. A single-byte encoding has a
table of 128 characters for the bytes from 0x80 on, with 0 where there is none. Each East Asian decoder is a step for
each byte over a state of four numbers, such as the first three bytes of gb18030 or the mode of ISO-2022-JP, and a
last step at the end; its index is a list of characters by pointer, and its encoder takes the first pointer of a
character, as the standard says, except that Big5 takes the last for six characters.

```mermaid
flowchart LR
    src["<b>encoding_rs/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>encoding_rs/specs</b><br/>the decoders and the tables"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>encoding_rs/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `Encoding::for_label(label)` | `Some(e)` only if `for_label label` is the number of `e`, and `None` only if it is none |
| `e.name()`, `e.output_encoding()` | `name` and `output_encoding` of `e` |
| `e.decode(bytes)` | The UTF-8 of `decode e bytes`, the encoding that it used, and its error flag |
| `e.decode_with_bom_removal(bytes)`, `e.decode_without_bom_handling(bytes)` | The UTF-8 and the error flag of `decode_with_bom_removal` and `decode_without_bom` |
| `e.encode(text)` | The bytes of `encode e` of the text's characters, the encoding, and the error flag |
| `d.decode_to_string(src, dst, last)` | Appends the UTF-8 of `piece` of the decoder's state and `src`, with the end if `last`; the new state is that of `steps` |
| `w.encode_from_utf8_to_vec(src, dst, last)` | Appends `encode_piece` of the encoder's state and `src`; the new state is `encode_next` |

Two theorems tie the pieces to the whole, in [`encoding_rs/proofs/Pieces.antt`](encoding_rs/proofs/Pieces.antt).
`in_pieces` says that the steps of `xs ++ ys` are the steps of `xs` and then of `ys` from where `xs` left the state,
so a cut anywhere changes nothing. `whole` says that a fresh decoder given the whole input as its last piece gives
`decode_without_bom`, and `encode_whole` says that a fresh encoder given a whole text gives `encode`.

Each inner function has a contract too: each decoder and its step, the search of a table, the digits of a reference,
the trimming and lowering of a label. Nothing panics, and every call ends.
[`encoding_rs/proofs/Tables.antt`](encoding_rs/proofs/Tables.antt) shows, by computing, that the code's tables are
the definition's, that they have no surrogate, and that every label in the code is the one in the definition. [`example`](example) turns old pages into
UTF-8, with a proof of what it gives.

### The definition is data

> [!IMPORTANT]
> Nothing can prove that the tables are the standard's, or that the definition's decoders are its algorithms. If they
> are wrong, the proof is of the wrong thing, and the answers are wrong in the same way.

[`tools/generate.py`](tools/generate.py) reads the crate's `src/data.rs` and the labels and names in its `src/lib.rs`,
and writes [`specs/Data.antt`](encoding_rs/specs/Data.antt), [`src/tables.rt`](encoding_rs/src/tables.rt) and
[`src/encodings.rt`](encoding_rs/src/encodings.rt). The crate keeps the East Asian indexes in forms of its own, so
their entries come from the crate itself: [`tests/oracle/src/bin/indexes.rs`](tests/oracle/src/bin/indexes.rs) decodes
the bytes of each pointer with it and writes what it gets, and the script reads that file. The decoders were written
from the standard's sections 4 and 9 to 15, which the crate's code follows. The vector test compares the whole
program with the crate.

```bash
cargo run --release --manifest-path tests/oracle/Cargo.toml --bin indexes -- INDEXES
python3 -I tools/generate.py CRATE INDEXES --compare      # says whether the files here are what it would write
```

where `CRATE` is the folder of the crate's source, 0.8.44. The larger indexes are kept in pieces of 8,000 entries,
since Rattle computes the value of a static of up to about 10,000.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the public ones in [`encoding_rs/src/lib.rt`](encoding_rs/src/lib.rt), the
  decoders in [`specs/Lib.antt`](encoding_rs/specs/Lib.antt), and [the tables](#the-definition-is-data).
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes or what can be learnt from its timing. A program can still end
because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| | Code | Contracts and specification | Proofs |
|:--|--:|--:|--:|
| Tables, names and labels | 13,269 | 13,505 | 395 |
| The rest | 1,650 | 700 | 3,079 |

The tables needed no proof by hand: the proof checker computes that each of the 3,584 characters of the single-byte
encodings and the 87,588 entries of the five East Asian indexes is no surrogate, that each piece of an index in the code
is the definition's, and that each of the 228 labels in the code's packed bytes is the definition's. What did need one is each loop's
link to the definition's recursion: a decoder that reads bytes by index, while the definition takes them off the
front of a list, and the UTF-8 decoder's state, whose invariant `Valid` says that the code point so far fits in the
bits of the bytes seen, so that the code never makes a `char` out of something too large. The search for a label runs
over the packed bytes by index, and its proof joins each slice to the definition's list of labels.

The East Asian encodings added about 550 lines of proof. Each lookup in an index splits on the piece that holds the
pointer, the search of the four-byte ranges of gb18030 follows the definition's recursion over the 206 ranges, and
each encoder's search of an index follows the definition's `first_at` one entry at a time. The decoders' steps and the
encoders of single characters needed almost nothing by hand, once the searches were shut so that the tactic doesn't
open a recursion over 23,940 entries.

The encoders then got reverse tables, and about 400 more lines of proof, with another 450 written by a program for
the lookups in their pieces. For each of the five searches that the encoders make, a tree of the first pointer for
each character is built in one pass over the index, in the definition's own terms, and laid out in two levels: for
each block of 256 characters a number, and the blocks that have any character. The proof checker computes that
layout and compares it with the tables of the code, in about a minute for all five. The lemmas show that a lookup in
the two levels is a lookup in the tree, and that the tree finds what `first_at` finds, so the contracts still say
`first_at`. Big5 has characters past U+FFFF, so its keys have 18 bits.

The fast paths took most of the other proofs. A run of ASCII bytes is copied in one go, and its proof shows that the
definition, given those bytes one at a time, gives them back unchanged. A stretch of valid UTF-8 is copied in one go
too, and its proof shows that the byte-at-a-time decoder, run over the bytes of any list of characters, gives that list
and no error, so that the code may skip the decoder there. When encoding, a run of ASCII bytes at the front of the text
is the same number of characters, which the proof shows from the bytes of the first character that isn't ASCII.

Decoding and encoding in pieces took about 360 lines of proof. The decoder and the encoder reuse the step functions
of the whole decoders, so their contracts came with little help; the work is in `whole` and `encode_whole`, which
show by cases on the encoding that one step at a time, from a fresh state, is what each whole decoder and encoder
does.

## Design

```mermaid
flowchart LR
    label["label"] --> trim["<b>trim</b> and <b>lower</b>"]
    trim --> find["<b>label_id</b><br/>228 labels, packed"]
    find --> enc["Encoding"]
    bytes["bytes"] --> bom{"byte order mark?"}
    enc --> bom
    bom --> which{"which encoding?"}
    which -- "UTF-8" --> u8["valid stretches at once,<br/>the standard's decoder at a fault"]
    which -- "UTF-16" --> u16["pairs of bytes,<br/>and a lead surrogate"]
    which -- "single-byte" --> single["runs of ASCII, 32 bytes at a time,<br/>else <b>SINGLES</b>, 128 characters each"]
    which -- "x-user-defined, replacement" --> other["arithmetic"]
    which -- "East Asian" --> east["a step for each byte,<br/>and the <b>indexes</b>"]
    u8 --> text["String"]
    u16 --> text
    single --> text
    other --> text
    east --> text
    classDef look fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class find,single,east look
    class text done
```

The 28 tables are one array of 3,584 numbers. To encode a character into a single-byte encoding, the code searches
the encoding's 128 entries, where the crate has a faster reverse index. The East Asian decoders look a pair up in
its index at once, and their encoders look the character up in two levels of reverse tables: the number of its block
of 256 characters, then its entry in that block, which is one more than its pointer, or 0 for none. The five reverse
tables have 153,088 entries, which the code keeps as `u16`.

The decoders and encoders take runs of ASCII 32 bytes at a time: `starts_ascii` compares 32 bytes with 0x80 in one
AVX2 instruction, and `ascii_end` finds where the run ends. The run is then copied in one go, behind the same
contracts as before. The UTF-8 decoder asks the standard library's proved `from_utf8` how far the bytes are valid,
copies that stretch, and runs the standard's algorithm only from the first byte that is wrong.

## API

| Part | What it is |
|:--|:--|
| `struct Encoding` | One of the 40 encodings; `Copy` |
| `UTF_8`, `WINDOWS_1252`, … | A constant for each of them, named as in the crate |
| `Encoding::for_label(&[u8]) -> Option<Encoding>` | The encoding that a label names |
| `name(self) -> &'static str`, `output_encoding(self) -> Encoding` | Its name as the standard writes it, and the encoding that `encode` writes |
| `decode(self, &[u8]) -> (String, Encoding, bool)` | Sniffs a byte order mark, and gives the text, the encoding used, and whether there were errors |
| `decode_with_bom_removal(self, &[u8]) -> (String, bool)` | Leaves out a byte order mark of this encoding |
| `decode_without_bom_handling(self, &[u8]) -> (String, bool)` | Leaves a byte order mark as it is |
| `encode(self, &str) -> (Vec<u8>, Encoding, bool)` | The bytes, the encoding, and whether a character was written as `&#NNNN;` |
| `new_decoder_without_bom_handling(self) -> Decoder` | A decoder that takes its input in pieces, and keeps a byte order mark |
| `Decoder::decode_to_string(&mut self, &[u8], &mut String, bool) -> (CoderResult, usize, bool)` | Decodes a piece, and the end if the last argument is true: the result, the bytes read, and whether there were errors |
| `new_encoder(self) -> Encoder` | An encoder into `output_encoding`, which takes its text in pieces |
| `Encoder::encode_from_utf8_to_vec(&mut self, &str, &mut Vec<u8>, bool) -> (CoderResult, usize, bool)` | Encodes a piece, and the end if the last argument is true |

In the crate the constants are `&'static Encoding` and the results are `Cow`s, which borrow the input when nothing
changes. Here an `Encoding` is a small value, and the results are always new. The crate's decoder and encoder write
into a buffer of a fixed size and say `OutputFull` when it is full; here they read all of a piece, let the `String`
or `Vec` grow, and always say `InputEmpty`.

### What is missing

- `new_decoder` and `new_decoder_with_bom_removal`, which sniff a byte order mark in pieces, the decoders and
  encoders into slices and UTF-16, and the functions without replacement, such as
  `decode_without_bom_handling_and_without_replacement`.
- `for_label_no_replacement`, `is_single_byte`, `is_ascii_compatible`, the module `mem`, and the
  crate's features `serde`, `simd-accel` and `fast-*`.
- Other systems than x86-64 Linux.

## Use it with an AI model

[`skills/encoding_rs-rattle`](skills/encoding_rs-rattle/SKILL.md) is a skill for Claude Code and other tools that
read [Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/encoding_rs-rattle
/plugin install encoding_rs-rattle@encoding_rs-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/encoding_rs-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Read a file whose encoding a header names, turn it into UTF-8, and prove that bytes below 0x80 come out unchanged.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`encoding_rs/src`](encoding_rs/src) | The code with its contracts, the tables, and the constants |
| [`encoding_rs/specs`](encoding_rs/specs) | The decoders, the encoders and the labels as a definition, and the tables |
| [`encoding_rs/proofs`](encoding_rs/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes what the Rust crate gives for 12.9 million inputs |
| [`tests/vector_test`](tests/vector_test) | The proved program that compares its own results with them |
| [`tools`](tools) | Writes the tables from the crate's source |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

For each of the 40 encodings, the proved program decodes, in all three ways, the empty text, every byte, every pair
of bytes for UTF-8, UTF-16 and the East Asian encodings, and random lists of bytes: 200,000 for UTF-8 and UTF-16,
20,000 for the others, and 200,000 more for the East Asian ones. The random bytes lean on the ones where decoders
differ: those after 0xE0, 0xED, 0xF0 and 0xF4, continuation bytes, lead and trail surrogates, byte order marks, lead
and trail bytes at the edges of their ranges, four-byte sequences of gb18030, and the escapes of ISO-2022-JP, whole
and cut off. It encodes every character below U+3000, every 97th above it, every character of the Basic Multilingual
Plane for the East Asian encodings, and random texts, 20,000 or 100,000 for an East Asian encoding, made mostly of the
characters that the encoding has, and others that it doesn't have. It looks up each of the crate's 228 labels as it
is, in capitals, and 20 times with whitespace, random case and sometimes a byte changed, and 20,000 random short
labels. All 12,901,680 results are those of the Rust crate 0.8.44. Each input decoded without handling a byte order
mark is decoded once more in three pieces by a `Decoder`, and each text once more in two pieces by an `Encoder`, and
those results are the same too. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Fifty-one planted bugs that count, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

| Bug | Where | How the build refused it |
|---|---|---|
| `high_char` reads the table entry before | `high_char` | an open goal: the index `(encoding - 5) * 128 + (b - 127)` may be 3,584 |
| x-user-defined decodes bytes from 0x80 to U+F780 on | `decode_user_defined` | an open goal: the loop's invariant |
| A single-byte decoder starts with the error flag set | `decode_single` | an open goal: the loop's invariant at its start |
| UTF-8 takes overlong forms after E0 | `utf8_start` | an open goal: `result.0 ≡ (specs.utf8_start b).2` |
| UTF-8 takes surrogates after ED | `utf8_start` | an open goal: the same |
| UTF-8 drops the byte after a broken sequence | `utf8_step` | an open goal: `result.0 ≡ (specs.utf8_step state b).2` |
| UTF-8 forgets a sequence cut off at the end | `decode_utf8` | an open goal: `result.0 ≡ encode_all (specs.decode_utf8 bytes.now).0` |
| UTF-16 joins surrogates by 9 bits | `utf16_after` | an open goal: `out.new ≡ out.old ++ encode_all (specs.utf16_after lead unit).0` |
| UTF-16BE reads the two bytes of a unit the other way | `decode_utf16` | a proof fails, with the unit 55,513 where the definition has 55,768 |
| UTF-16 starts as if after a lead surrogate | `decode_utf16` | an open goal: the loop's invariant at its start |
| The mark FF FE is taken for UTF-16BE | `bom` | an open goal: `result ≡ specs.bom bytes.now` |
| `decode_with_bom_removal` removes any mark | `decode_with_bom_removal` | an open goal: its contract's `text` |
| A reference ends with a colon | `push_reference` | an open goal: `out.new ≡ out.old ++ specs.reference c` |
| `encode` into UTF-16 says UTF-16 | `encode` | an open goal: its contract's `encoding` |
| `output_encoding` keeps replacement | `output_encoding` | an open goal: `result.id ≡ specs.output_encoding self.id` |
| A vertical tab is taken for whitespace | `is_space` | an open goal: `result ≡ specs.is_space b` |
| Lowering moves letters one too far | `lowered` | an open goal: the loop's invariant |
| A label keeps its whitespace at the end | `label_id` | an open goal: the loop's invariant at its start |
| A label gives the encoding of the next one | `label_id` | an open goal: `i + 1 < 190`, when the code had 190 labels |
| The name of windows-1252 is capitalized | `name` | an open goal: `result.now ≡ specs.name id` |
| The test for 32 bytes of ASCII looks one byte late | `starts_ascii` | an open goal: `from_slice` may be given fewer than 32 bytes |
| The scan for ASCII steps 33 bytes after it checked 32 | `ascii_end` | a proof fails, with the scan at 33 in 32 bytes |
| The scan for ASCII steps two bytes after it checked one | `ascii_end` | a proof fails, with the scan at 2 in 1 byte |
| A single-byte decoder skips the byte after one that is no ASCII | `decode_single` | a proof fails, at the byte 2 of 1 |
| x-user-defined skips the byte after a run of ASCII | `decode_user_defined` | a proof fails, at the byte 1 of none |
| EUC-KR reads the trail byte one too low | `euc_kr_step` | an open goal: `out.new ≡ out.old ++ encode_all (specs.euc_kr_step s b).0` |
| GBK takes trail bytes from 0x80 on one too low | `gb_two` | an open goal: `out.new ≡ out.old ++ encode_all (specs.gb_two lead b).0` |
| gb18030 puts the planes past the first one character late | `gb_four` | an open goal: `result ≡ specs.gb_four p` |
| Big5 swaps the macron and the caron after Ê | `big5_pair` | an open goal: its contract's `out` |
| EUC-JP moves the half-width katakana by one | `euc_jp_step` | an open goal: its contract's `out` |
| Shift_JIS moves its private use area by one | `sjis_pair` | an open goal: its contract's `out` |
| ISO-2022-JP takes ESC ( J for katakana | `iso_target` | an open goal: `result ≡ specs.iso_target lead b` |
| ISO-2022-JP sets no error for an ESC at the end | `east_end` | an open goal: its contract's `error` |
| EUC-KR encodes the trail byte one too low | `euc_kr_bytes` | an open goal: `out.new ≡ out.old ++ (specs.euc_kr_char c).0` |
| gb18030 reads the block of its reverse table after the right one | `gb18030_pointer` | a proof fails, with the head 1 and the character 0 |
| Big5 reads the heads of the reverse table of EUC-KR | `big5_pointer` | an open goal: the index `c / 256` may be 256 or more |
| GBK and gb18030 encode by the reverse table of EUC-KR | `gb_bytes` | an open goal: `out.new ≡ out.old ++ (specs.gb_char extended c).0` |
| Shift_JIS encodes by the pointers of jis0208 | `sjis_bytes` | an open goal: `out.new ≡ out.old ++ (specs.sjis_char c).0` |
| EUC-JP encodes by the pointers of Shift_JIS | `euc_jp_bytes` | an open goal: a byte `p / 94 + 161` may be 256 or more |
| ISO-2022-JP writes ESC ( I for Roman | `iso_bytes` | an open goal: `out.new ≡ out.old ++ (specs.iso_char state c).0` |
| gb18030 writes the third of four bytes one too low | `gb_bytes` | an open goal: its contract's `out` |
| Big5 takes the first pointer for every character | `big5_bytes` | an open goal: its contract's `out` and `error` |
| ISO-2022-JP ends in Roman without the escape back | `encode_iso2022` | an open goal: `result.0 ≡ (specs.encode_iso 0 (characters_of text.now)).0` |
| The decoder reads UTF-16LE units the other way | `Decoder::step` | an open goal: `dst.new ≡ dst.old ++ encode_all (specs.step self.old b).0` |
| The decoder of replacement gives U+FFFD for every byte | `Decoder::step` | an open goal: `self.new ≡ (specs.step self.old b).2` |
| The decoder forgets a UTF-8 sequence cut off at the end | `Decoder::stop` | an open goal: `dst.new ≡ dst.old ++ encode_all (specs.stop self.now).0` |
| The decoder keeps the first byte of a UTF-16 unit after the unit | `Decoder::step` | an open goal: `self.new ≡ (specs.step self.old b).2` |
| The last piece is decoded without its end | `decode_to_string` | an open goal: its contract's `out` |
| The encoder of ISO-2022-JP ends without the escape back | `encode_from_utf8_to_vec` | an open goal: its contract's `out` |
| The encoder keeps its ISO-2022-JP state after the last piece | `encode_from_utf8_to_vec` | an open goal: `self.new ≡ specs.encode_next self.old (characters_of src.now) last` |
| An encoder into UTF-8 writes nothing | `encode_from_utf8_to_vec` | an open goal: its contract's `out` |

Thirteen more were refused, but they aren't counted, since the refusal shows no value or goal that the bug makes false:
a single-byte decoder that sets no error flag for a byte with no character, x-user-defined encoding U+F700 to U+F77F,
the scan for ASCII taking the byte 0x80 one at a time, the UTF-8 decoder taking its fast path inside a character, and
windows-1252 encoding copying all the rest of the text for a run of ASCII (refused because a proof names a step that
the bug renamed or removed); the search for a label stopping before the last one, the test for 32 bytes of ASCII
comparing with 0x81, a valid stretch of UTF-8 claiming one byte more, x-user-defined encoding keeping the last byte of
a run, and the UTF-8 decoder skipping the byte after a broken one (refused because a proof names a number or a term
that the bug changed); the reverse table of EUC-KR giving one more than the pointer (refused because `grind` found no
proof, with no values); and a generator that keeps the last pointer of a character, or that searches the two ranges of
Shift_JIS in the other order (refused because the computed table is not the one that the index gives, with no values).

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it.

</details>

## Benchmarks

Decoding 200,000 characters of text, and encoding them, in one call. The Japanese text is mostly hiragana, with ASCII
and some kanji. This is the time for one character, and the
lower the better. `Rust` is `encoding_rs` 0.8.44, compiled by rustc 1.97 with LTO. Rattle always assumes a processor
with AVX2, and the last column lets rustc assume it too.

| Text | Call | This crate | Rust | Rust with AVX2 |
|:--|:--|--:|--:|--:|
| English | UTF-8 `decode_without_bom_handling` | 0.041 ns | 0.017 ns | **0.012 ns** |
| Russian and Chinese | UTF-8 `decode_without_bom_handling` | 2.01 ns | **0.219 ns** | **0.219 ns** |
| Russian and Chinese | UTF-16LE `decode_without_bom_handling` | 12.75 ns | 9.62 ns | **9.61 ns** |
| French | windows-1252 `decode_without_bom_handling` | 5.09 ns | 3.56 ns | **3.55 ns** |
| French | windows-1252 `encode` | 10.10 ns | **4.21 ns** | 4.25 ns |
| Japanese | Shift_JIS `decode_without_bom_handling` | 28.1 ns | **9.05 ns** | 9.11 ns |
| Japanese | Shift_JIS `encode` | **15.4 ns** | 58.9 ns | 36.7 ns |

These are the best of 5 runs of 21 each, all three columns in one job, on a shared cloud machine (Intel Xeon at 2.2
GHz) that other jobs used at the same time. For valid UTF-8 the crate only checks the input, with its own checks of
whole words, and hands it back without a copy. This one checks it with the standard library's `from_utf8`, whose
automaton reads one byte at a time outside runs of ASCII, and copies it into a new `String`; that is most of the
difference in the second row. To encode into Shift_JIS, this one looks each character up in two levels of a reverse
table, which is faster on this text than the crate's encoder.
`bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Why are the tables of the encoders checked by computation?

The standard defines each pointer as the first one in the index for the character, which is a search. The reverse
tables make it a lookup, and a mistake in them would give a wrong pointer for some characters. So the proof builds
the same tables from the index in the definition, and the checker compares them, entry by entry; a lemma joins the
lookup to the search for every character at once.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `encoding_rs` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src/lib.rt`, the definition in `specs/Lib.antt` and the tables in
`specs/Data.antt`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //encoding_rs:encoding_rs.dev` is faster than a build and lists
the goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/encoding_rs-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does, and so
does a wrong table or step in the definition. [RustSec](https://rustsec.org) has no advisory for the Rust crate.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

encoding_rs-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The interface and the tables are those of [`encoding_rs`](https://github.com/hsivonen/encoding_rs) by Henri Sivonen,
copyright Mozilla Foundation, which is under the Apache-2.0 or MIT license, as you choose. Its data is from the Encoding
Standard of WHATWG, under the BSD 3-Clause license. The terms are in [`licenses/encoding_rs`](licenses/encoding_rs).
Neither the authors of the crate nor WHATWG has a part in this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes
from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
