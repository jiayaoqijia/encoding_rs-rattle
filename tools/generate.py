# Copyright 2026 The encoding_rs-rattle Authors
# SPDX-License-Identifier: GPL-3.0-only

"""Makes the data of the definition, and the tables of the code, from the source of the Rust crate encoding_rs 0.8.44.

    python3 -I tools/generate.py CRATE INDEXES              writes the three files that are named below
    python3 -I tools/generate.py CRATE INDEXES --compare    writes nothing, and says whether they are what it would write

CRATE is the folder of the crate's source. It reads the names of the encodings and the labels from its `src/lib.rs`,
and the tables of the single-byte encodings from its `src/data.rs`, which the crate made from the WHATWG Encoding
Standard's indexes. The crate keeps the East Asian indexes in pieces, for speed, so INDEXES is a file of them whole,
as the crate decodes them: `tests/oracle/src/bin/indexes.rs` writes it. It writes
  encoding_rs/specs/Data.antt    the encodings, their names, the labels and the tables
  encoding_rs/src/tables.rt      the same for the code
  encoding_rs/src/encodings.rt   the constants of the encodings, and their names

"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent / "encoding_rs"
WIDTH = 120
HEAD = "{c} Copyright 2026 The encoding_rs-rattle Authors\n{c} SPDX-License-Identifier: GPL-3.0-only AND BSD-3-Clause\n\n"

# The encodings that are not single-byte ones, by their numbers here.
OTHERS = ["UTF-8", "UTF-16LE", "UTF-16BE", "replacement", "x-user-defined"]
EAST_ASIAN = ["GBK", "gb18030", "Big5", "EUC-JP", "ISO-2022-JP", "Shift_JIS", "EUC-KR"]


def lines(items, indent="    "):
    out, line = [], indent
    for item in items:
        piece = item + ", "
        if len(line + piece.rstrip()) > WIDTH:
            out.append(line.rstrip())
            line = indent
        line += piece
    out.append(line.rstrip().rstrip(","))
    return "\n".join(out)


def read(crate):
    lib = (crate / "src" / "lib.rs").read_text(encoding="utf-8")
    data = (crate / "src" / "data.rs").read_text(encoding="utf-8")
    names = {}
    for init, name in re.findall(r"pub static (\w+)_INIT: Encoding = Encoding \{\s*name: \"([^\"]+)\"", lib):
        names[init] = name
    sorted_labels = re.search(r"static LABELS_SORTED: \[&'static str; (\d+)\] = \[(.*?)\];", lib, re.S)
    labels = re.findall(r"\"([^\"]+)\"", sorted_labels.group(2))
    of_label = re.findall(r"&(\w+)_INIT", re.search(r"static ENCODINGS_IN_LABEL_SORT.*?\];", lib, re.S).group(0))
    if len(labels) != int(sorted_labels.group(1)) or len(of_label) != len(labels):
        sys.exit("the labels aren't as expected")
    order = re.findall(r"pub (\w+): \[u16; 128\]", re.search(r"pub struct SingleByteData \{(.*?)\}", data, re.S).group(1))
    body = re.search(r"pub static SINGLE_BYTE_DATA: SingleByteData = SingleByteData \{(.*?)\n\};", data, re.S).group(1)
    tables = {}
    for field, numbers in re.findall(r"(\w+): \[(.*?)\]", body, re.S):
        values = [int(it, 16) for it in re.findall(r"0x[0-9A-Fa-f]+", numbers)]
        if len(values) != 128:
            sys.exit(f"the table {field} doesn't have 128 entries")
        tables[field] = values
    single = []
    for field in order:
        single.append((field.upper(), tables[field]))
    # ISO-8859-8-I decodes as ISO-8859-8 does.
    single.append(("ISO_8859_8_I", tables["iso_8859_8"]))
    for init, _ in single:
        if init not in names:
            sys.exit(f"no encoding {init}")
    init_of = {name: init for init, name in names.items()}
    encodings = [(it.replace("-", "_").upper(), it) for it in OTHERS] + [(init, names[init]) for init, _ in single]
    encodings += [(init_of[it], it) for it in EAST_ASIAN]
    number = {names_[0]: i for i, names_ in enumerate(encodings)}
    number["UTF_16LE"] = 1
    found = [(label, number[init]) for label, init in zip(labels, of_label)]
    return encodings, single, found


def indexes(path):
    out = {}
    for line in pathlib.Path(path).read_text(encoding="utf-8").splitlines():
        name, count, *entries = line.split()
        if len(entries) != int(count):
            sys.exit(f"the index {name} is cut short")
        out[name] = [int(it, 16) for it in entries]
    four = out.pop("gb18030_four")
    if len(four) != 39420 or four[7457] != 0xE7C7:
        sys.exit("the four-byte pointers of gb18030 aren't as expected")
    # The standard's ranges of gb18030: where each run of pointers starts, and its first character. Pointer 7457 is
    # U+E7C7, apart from the ranges.
    pointers, codes = [], []
    for p, c in enumerate(four):
        if p == 7457:
            continue
        if not pointers or c - p != codes[-1] - pointers[-1]:
            pointers.append(p)
            codes.append(c)
    out["range_pointers"], out["range_codes"] = pointers, codes
    return {(k if k.startswith("range") else k + "_index"): v for k, v in out.items()}


# Rattle computes the values of statics up to about 10,000 entries, so the larger tables come in pieces.
PIECE = 8000


def nest(names):
    """`a ++ (b ++ c)`: the pieces joined from the right, as the proofs take them apart."""
    return names[0] if len(names) == 1 else f"{names[0]} ++ " + (f"({nest(names[1:])})" if len(names) > 2 else names[1])


def chunks(values):
    return [values[i:i + PIECE] for i in range(0, len(values), PIECE)] if len(values) > PIECE else [values]


# The East Asian tables: their names in the definition and the code, and what each is.
TABLES = [
    ("euc_kr_index", "EUC_KR_INDEX", "index EUC-KR: the character of each pointer, 190 for each lead byte from 0x81"),
    ("gb18030_index", "GB18030_INDEX", "index gb18030: the character of each two-byte pointer, 190 for each lead byte from 0x81"),
    ("range_pointers", "RANGE_POINTERS", "The four-byte pointers of gb18030 where a run of characters starts"),
    ("range_codes", "RANGE_CODES", "The first character of each run"),
    ("big5_index", "BIG5_INDEX", "index Big5: the character of each pointer, 157 for each lead byte from 0x81"),
    ("jis0208_index", "JIS0208_INDEX", "index jis0208: the character of each pointer, 188 for each lead byte of Shift_JIS"),
    ("jis0212_index", "JIS0212_INDEX", "index jis0212: the character of each pointer, 94 for each lead byte from 0xA1"),
    ("katakana_index", "KATAKANA_INDEX", "index ISO-2022-JP katakana: the full-width character of each half-width one"),
]


# The reverse tables, in two levels: for each character below U+10000, one more than the first pointer of the index
# that the standard's encoder finds for it, and 0 for none. The searches are over ranges of the index, the first range
# first. `heads` has, for each block of 256 characters, 0 if no character of it was put, or one more than its number in
# `blocks`, which has 256 entries for each block.
# Big5 has characters past U+FFFF, so its keys have 18 bits.
REVERSE = [
    ("rev_euc_kr", "REV_EUC_KR", "euc_kr_index", [(0, 23750)], 16),
    ("rev_gb18030", "REV_GB18030", "gb18030_index", [(0, 23940)], 16),
    ("rev_big5", "REV_BIG5", "big5_index", [(5024, 14758)], 18),
    ("rev_jis0208", "REV_JIS0208", "jis0208_index", [(0, 8836)], 16),
    ("rev_sjis", "REV_SJIS", "jis0208_index", [(0, 8272), (8836, 2444)], 16),
]
BLOCK = 256
PIECE_BLOCKS = 32


def reverse_of(index, ranges, width):
    put = {}
    for start, fuel in reversed(ranges):
        for p in range(start + fuel - 1, start - 1, -1):
            if index[p] < 2 ** width:
                put[index[p]] = p + 1
    used = sorted(set(c // BLOCK for c in put))
    heads = [used.index(b) + 1 if b in used else 0 for b in range(2 ** width // BLOCK)]
    blocks = [put.get(b * BLOCK + i, 0) for b in used for i in range(BLOCK)]
    return heads, blocks


def bytes_of(text):
    return "[ " + ", ".join(str(ord(it)) for it in text) + " ]"


def make(crate, index_file):
    encodings, single, labels = read(crate)
    tables = indexes(index_file)
    data = HEAD.format(c="--")
    data += ("-- By `tools/generate.py`, from the source of the Rust crate encoding_rs 0.8.44: the encodings that this port\n"
             "-- has, with their names, the labels that name them, and the tables of the single-byte ones. The crate made\n"
             "-- its tables from the indexes of the WHATWG Encoding Standard.\n\n")
    data += "from Prim.Native.Nat use ℕ\nfrom std.List use List, [], ◌++◌, ◌∷◌\n\n"
    for i, (const, name) in enumerate(encodings):
        data += f"abbrev pub {const} : ℕ\n{const} = {i}\n"
    data += f"\n-- How many encodings there are, and the number of the first single-byte one.\n"
    data += f"abbrev pub encodings : ℕ\nencodings = {len(encodings)}\nabbrev pub first_single : ℕ\nfirst_single = {len(OTHERS)}\n"
    data += f"abbrev pub singles_end : ℕ\nsingles_end = {len(OTHERS) + len(single)}\n\n"
    data += "-- The name of each encoding, in ASCII.\nabbrev pub names : List (List ℕ)\nnames = [\n"
    data += ",\n".join(f"    {bytes_of(name)}" for _, name in encodings) + "\n  ]\n\n"
    data += ("-- The labels, in ASCII and in lower case, with the number of the encoding that each names, in the order of\n"
             "-- the crate's sorted list.\nunfoldable pub labels : List (List ℕ × ℕ)\nlabels = [\n")
    data += ",\n".join(f"    ({bytes_of(label)}, {n})" for label, n in labels) + "\n  ]\n\n"
    data += ("-- The character of each byte from 0x80 on, for each single-byte encoding in turn: 128 numbers each. 0 is a\n"
             "-- byte that the encoding doesn't have.\nunfoldable pub singles : List ℕ\nsingles = [\n")
    data += lines([f"0x{v:04X}" for _, table in single for v in table]) + "\n  ]\n"
    for name, _, what in TABLES:
        pieces = chunks(tables[name])
        data += f"\n-- {what}, by the Rust crate. 0 is none."
        if len(pieces) == 1:
            data += f"\nunfoldable pub {name} : List ℕ\n{name} = [\n" + lines([f"0x{v:X}" for v in pieces[0]]) + "\n  ]\n"
            continue
        data += f" In pieces of {PIECE}, as the code keeps it.\n"
        for i, piece in enumerate(pieces):
            data += f"unfoldable pub {name}_{i} : List ℕ\n{name}_{i} = [\n" + lines([f"0x{v:X}" for v in piece]) + "\n  ]\n"
        data += f"unfoldable pub {name} : List ℕ\n{name} = " + nest([f"{name}_{i}" for i in range(len(pieces))]) + "\n"
    for name, _, index, ranges, width in REVERSE:
        heads, blocks = reverse_of(tables[index], ranges, width)
        pieces = [blocks[k:k + PIECE_BLOCKS * BLOCK] for k in range(0, len(blocks), PIECE_BLOCKS * BLOCK)]
        data += (f"\n-- The reverse table of `{index}` over " + ", then ".join(f"{f} pointers from {s}" for s, f in ranges)
                 + f": {len(blocks) // BLOCK} blocks.\n")
        data += f"unfoldable pub {name}_heads : List ℕ\n{name}_heads = [\n" + lines([str(v) for v in heads]) + "\n  ]\n"
        for k, piece in enumerate(pieces):
            data += f"unfoldable pub {name}_{k} : List ℕ\n{name}_{k} = [\n" + lines([str(v) for v in piece]) + "\n  ]\n"
        data += f"unfoldable pub {name}_blocks : List ℕ\n{name}_blocks = " + nest([f"{name}_{k}" for k in range(len(pieces))]) + "\n"
    code = HEAD.format(c="//")
    code += ("//! The tables, by `tools/generate.py` from the source of the Rust crate encoding_rs 0.8.44. The proof checker\n"
             "//! compares them with the definition.\n\n")
    code += "/// The character of each byte from 0x80 on, for each single-byte encoding in turn: 0 for a byte that it lacks.\n"
    code += f"pub(crate) static SINGLES: [u16; {len(single) * 128}] = [\n{lines([f'0x{v:04X}' for _, table in single for v in table])}\n];\n\n"
    flat = [ord(c) for label, _ in labels for c in label]
    starts, at = [], 0
    for label, _ in labels:
        starts.append(at)
        at += len(label)
    starts.append(at)
    for name, const, what in TABLES:
        pieces = chunks(tables[name])
        for i, piece in enumerate(pieces):
            label = const if len(pieces) == 1 else f"{const}_{i}"
            code += f"/// {what}" + ("" if len(pieces) == 1 else f", from pointer {i * PIECE} on") + ". 0 is none.\n"
            code += f"pub(crate) static {label}: [u32; {len(piece)}] = [\n{lines([f'0x{v:X}' for v in piece])}\n];\n\n"
    for name, const, index, ranges, width in REVERSE:
        heads, blocks = reverse_of(tables[index], ranges, width)
        code += f"/// For each block of 256 characters, 0 or one more than its number in `{const}_k`.\n"
        code += f"pub(crate) static {const}_HEADS: [u8; {len(heads)}] = [\n{lines([str(v) for v in heads])}\n];\n\n"
        for k in range(0, len(blocks), PIECE_BLOCKS * BLOCK):
            piece = blocks[k:k + PIECE_BLOCKS * BLOCK]
            code += (f"/// One more than the first pointer of `{index}` for each character of blocks {k // BLOCK} on, "
                     "and 0 for none.\n")
            code += f"pub(crate) static {const}_{k // (PIECE_BLOCKS * BLOCK)}: [u16; {len(piece)}] = [\n{lines([str(v) for v in piece])}\n];\n\n"
    code += "/// The labels, one after the other, in ASCII and in lower case.\n"
    code += f"pub(crate) static LABEL_BYTES: [u8; {len(flat)}] = [\n{lines([str(it) for it in flat])}\n];\n\n"
    code += "/// Where each label starts in `LABEL_BYTES`, and then where the last ends.\n"
    code += f"pub(crate) static LABEL_STARTS: [u16; {len(starts)}] = [\n{lines([str(it) for it in starts])}\n];\n\n"
    code += "/// The number of the encoding that each label names.\n"
    code += f"pub(crate) static LABEL_ENCODINGS: [u8; {len(labels)}] = [\n{lines([str(n) for _, n in labels])}\n];\n\n"
    code = code.rstrip() + "\n"
    consts = HEAD.format(c="//").replace(" AND BSD-3-Clause", "")
    consts += "//! The encodings, by `tools/generate.py` from the source of the Rust crate encoding_rs 0.8.44.\n\n"
    consts += "use super::Encoding;\n\n"
    for i, (const, name) in enumerate(encodings):
        consts += f"/// The encoding {name}.\npub const {const}: Encoding = Encoding {{ id: {i} }};\n\n"
    consts += "/// The name of an encoding.\npub(crate) fn name_of(id: u8) -> &'static str\n    ensures { result.now ≡ specs.name id }\n{\n    match id {\n"
    for i, (_, name) in enumerate(encodings):
        consts += f"        {i} => \"{name}\",\n"
    consts += "        _ => \"\",\n    }\n}\n"
    return {ROOT / "specs" / "Data.antt": data, ROOT / "src" / "tables.rt": code, ROOT / "src" / "encodings.rt": consts}, encodings, labels


def main():
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    files, encodings, labels = make(pathlib.Path(sys.argv[1]), sys.argv[2])
    if "--compare" in sys.argv:
        stale = [str(path) for path, text in files.items() if path.read_text(encoding="utf-8") != text]
        print("\n".join(stale) if stale else "all files are as this program writes them")
        sys.exit(1 if stale else 0)
    for path, text in files.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    print(f"{len(encodings)} encodings, {len(labels)} labels")


if __name__ == "__main__":
    main()
