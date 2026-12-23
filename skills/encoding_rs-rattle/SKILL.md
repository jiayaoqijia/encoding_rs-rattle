---
name: encoding_rs-rattle
description: "Use encoding_rs-rattle, the text encodings of the web for Rattle, with proofs: decode bytes in UTF-8, UTF-16, a single-byte encoding such as windows-1252, or an East Asian one such as Shift_JIS, GBK or Big5 into a String, encode text back, and find the encoding that a label names, as the WHATWG Encoding Standard and the Rust crate `encoding_rs` 0.8.44 do. Use when Rattle code (.rt files) reads text whose encoding a header, a meta tag or a file names, when porting Rust code that uses `encoding_rs`, or when a proof has to say what a decoder gives."
license: GPL-3.0-only
---

# encoding_rs-rattle

The encodings of the WHATWG Encoding Standard, as the Rust crate `encoding_rs` 0.8.44 has them, all 40 of them:
UTF-8, UTF-16LE, UTF-16BE, replacement, x-user-defined, the 28 single-byte encodings, and Shift_JIS, EUC-JP,
ISO-2022-JP, EUC-KR, GBK, gb18030 and Big5. The contracts are proved for every input, so your own proofs can build on
them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `encoding_rs-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/encoding_rs-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "encoding_rs_rattle")
   local_path_override(module_name = "encoding_rs_rattle", path = "../encoding_rs-rattle")
   ```

3. Add `"@encoding_rs_rattle//encoding_rs"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use encoding_rs::Encoding;

match Encoding::for_label(b" Latin1 ") {          // whitespace and case don't matter
    Some(e) => {
        let (text, used, errors) = e.decode(bytes);   // String, the encoding a BOM chose, any U+FFFD
        let (text, errors) = e.decode_without_bom_handling(bytes);
        let (out, used, errors) = e.encode("€ ☃");     // b"\x80 &#9731;", windows-1252, true
    }
    None => {}                                        // no such encoding
}
let (text, errors) = encoding_rs::UTF_8.decode_with_bom_removal(bytes);
```

- `latin1`, `ascii` and `iso-8859-1` name windows-1252, as the standard says.
- `decode` lets a byte order mark override the encoding; `decode_with_bom_removal` removes only this encoding's mark;
  `decode_without_bom_handling` keeps it as U+FEFF.
- Bad bytes become U+FFFD and set the flag. There are no functions without replacement.
- For input in pieces, use `new_decoder_without_bom_handling()` and `decode_to_string(piece, &mut out, last)`, or
  `new_encoder()` and `encode_from_utf8_to_vec(piece, &mut out, last)`. Each call reads all of its piece and returns
  `InputEmpty`; pass `last = true` with the final piece, which may be empty. The pieces give what the whole gives.
- `encode` writes UTF-8 for UTF-16LE, UTF-16BE and replacement (see `output_encoding`), and `&#N;` for a character
  that the encoding doesn't have.
- Encoding into an East Asian encoding looks the character up in reverse tables of two levels, which the proofs build
  from the indexes and compare with the code: a lookup is the same as the standard's search.
- The results are a `String` and a `Vec<u8>`, never a `Cow`. The constants, such as `UTF_8` and `WINDOWS_1252`, are
  values of type `Encoding`, not references.

## Prove with it

`Rattle.encoding_rs.specs` has the definitions, on lists of byte values and of character numbers, with an encoding
as its number (`UTF_8` is 0, `WINDOWS_1252` is 24, see `Data.antt`):

| Word | Meaning |
|:--|:--|
| `for_label label` | `Option ℕ`: the encoding that a label names |
| `decode_without_bom e bytes` | The characters and the error flag |
| `decode e bytes`, `decode_with_bom_removal e bytes` | The same, after the byte order mark is handled |
| `encode e characters text` | `((bytes, errors), encoding)`; for UTF-8 output the bytes are `text` itself |
| `decode_utf8`, `decode_utf16 big`, `decode_single e`, `high_char e b` | The parts, for proofs about one encoding |
| `decode_east e bytes`, `east_step e state b`, `east_char e c`, `encode_iso state cs` | The East Asian decoders and encoders; `SHIFT_JIS` is 38, `GBK` 33 |

A contract of `decode` says `result.0 ≡ encode_all (specs.decode self.id bytes.now).0.0`, where `encode_all` (from
`Rattle.core.specs.Text.Utf8`) is the UTF-8 of a list of characters. The field `id` of `Encoding` is private, so
speak of `e.id` only in clauses. The functions are `abbrev`, so a tactic can open them for a fixed input, except the searches of the
indexes (`first_at`, `last_at`) and of the ranges of gb18030 (`range_from`, `range_pointer_from`), which are
`unfoldable`: name them on an `unfolding` line.

[`example`](../../example) proves what turning a labelled text into UTF-8 gives, from the contracts alone.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes a quarter of an hour or more on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0, and its tables also under the BSD 3-Clause license of WHATWG. Tell the user if their
project isn't under a compatible license, because a program that contains the library can then not be distributed.
