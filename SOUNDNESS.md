# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Each of the three ways of decoding gives exactly the text and the error flag that the definition says**, for each of
the 40 encodings and every list of bytes: `decode`, which also gives the encoding that a byte order mark chose,
`decode_with_bom_removal` and `decode_without_bom_handling`. The text is the UTF-8 of the definition's list of
characters. The contracts are in [`encoding_rs/src/lib.rt`](encoding_rs/src/lib.rt), and the definition is in
[`encoding_rs/specs/Lib.antt`](encoding_rs/specs/Lib.antt), with the tables in
[`encoding_rs/specs/Data.antt`](encoding_rs/specs/Data.antt).

**`encode` gives exactly the bytes, the encoding and the error flag that the definition says**, for every encoding and
every text.

**`for_label` gives the definition's answer for every label**, and `name` and `output_encoding` too.

**Decoding and encoding in pieces give what the whole gives.** `Decoder::decode_to_string` and
`Encoder::encode_from_utf8_to_vec` follow the definition's steps from the state they keep, and
[`encoding_rs/proofs/Pieces.antt`](encoding_rs/proofs/Pieces.antt) proves that any cut of an input into pieces
gives the same steps, and that from a fresh state the whole input gives `decode_without_bom` and `encode`.

**The tables of the code are those of the definition**, and have no surrogate. The East Asian indexes are kept in
pieces in the code, and each piece is computed to be the definition's. That is computed in
[`encoding_rs/proofs/Tables.antt`](encoding_rs/proofs/Tables.antt).

**The encoders' reverse tables find what the standard's search finds**, for every character. They aren't part of the
definition: [`encoding_rs/proofs/Reverse.antt`](encoding_rs/proofs/Reverse.antt) builds them from the definition's
indexes, the checker computes that they are the code's, and lemmas show that a lookup in them is `first_at`.

**They never panic, and always end.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate has `unsafe` code, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Are the tables and the labels the crate's? | [`tools/generate.py`](tools/generate.py) writes them from the crate's `src/data.rs` and `src/lib.rs`, and the East Asian indexes from what the crate decodes for each pointer; the vector test compares every byte and every pair of bytes of every encoding |
| Are the definition's decoders the Encoding Standard's? | They were written from its algorithms, step by step, and the vector test compares 10,216,920 decodings and 2,659,744 encodings with the crate |
| Is it what a browser does? | Only as far as the browser follows the standard, as Firefox does with the crate |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does the time depend on the data? | Yes, on the bytes and the characters |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition and the tables.** Nothing proves them. If one is wrong, then the proof is of the wrong thing.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want. Each public one
  names a definition.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library, among them that a
  `String` is the UTF-8 of its characters.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The planted bugs were built with Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
