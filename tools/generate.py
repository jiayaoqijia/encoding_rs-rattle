# Copyright 2026 The encoding_rs-rattle Authors
# SPDX-License-Identifier: GPL-3.0-only

"""Makes the data of the definition, and the tables of the code, from the source of the Rust crate encoding_rs 0.8.44.

    python3 -I tools/generate.py CRATE              writes the two files that are named below
    python3 -I tools/generate.py CRATE --compare    writes nothing, and says whether they are what it would write

CRATE is the folder of the crate's source. It reads the names of the encodings and the labels from its `src/lib.rs`,
and the tables of the single-byte encodings from its `src/data.rs`, which the crate made from the WHATWG Encoding
Standard's indexes. It writes
  encoding_rs/specs/Data.antt    the encodings, their names, the labels and the tables
  encoding_rs/src/tables.rt      the same for the code
  encoding_rs/src/encodings.rt   the constants of the encodings, and their names

The labels of the seven East Asian encodings, which this port doesn't have, are left out.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent / "encoding_rs"
WIDTH = 120
HEAD = "{c} Copyright 2026 The encoding_rs-rattle Authors\n{c} SPDX-License-Identifier: GPL-3.0-only AND BSD-3-Clause\n\n"

# The encodings that are not single-byte ones, by their numbers here.
OTHERS = ["UTF-8", "UTF-16LE", "UTF-16BE", "replacement", "x-user-defined"]
EAST_ASIAN = {"Big5", "EUC-JP", "EUC-KR", "GBK", "gb18030", "ISO-2022-JP", "Shift_JIS"}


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
    encodings = [(it.replace("-", "_").upper(), it) for it in OTHERS] + [(init, names[init]) for init, _ in single]
    number = {names_[0]: i for i, names_ in enumerate(encodings)}
    number["UTF_16LE"] = 1
    found = []
    for label, init in zip(labels, of_label):
        if names[init] in EAST_ASIAN:
            continue
        found.append((label, number[init]))
    return encodings, single, found


def bytes_of(text):
    return "[ " + ", ".join(str(ord(it)) for it in text) + " ]"


def make(crate):
    encodings, single, labels = read(crate)
    data = HEAD.format(c="--")
    data += ("-- By `tools/generate.py`, from the source of the Rust crate encoding_rs 0.8.44: the encodings that this port\n"
             "-- has, with their names, the labels that name them, and the tables of the single-byte ones. The crate made\n"
             "-- its tables from the indexes of the WHATWG Encoding Standard.\n\n")
    data += "from Prim.Native.Nat use ℕ\nfrom std.List use List, [], ◌∷◌\n\n"
    for i, (const, name) in enumerate(encodings):
        data += f"abbrev pub {const} : ℕ\n{const} = {i}\n"
    data += f"\n-- How many encodings there are, and the number of the first single-byte one.\n"
    data += f"abbrev pub encodings : ℕ\nencodings = {len(encodings)}\nabbrev pub first_single : ℕ\nfirst_single = {len(OTHERS)}\n\n"
    data += "-- The name of each encoding, in ASCII.\nabbrev pub names : List (List ℕ)\nnames = [\n"
    data += ",\n".join(f"    {bytes_of(name)}" for _, name in encodings) + "\n  ]\n\n"
    data += ("-- The labels, in ASCII and in lower case, with the number of the encoding that each names, in the order of\n"
             "-- the crate's sorted list.\nunfoldable pub labels : List (List ℕ × ℕ)\nlabels = [\n")
    data += ",\n".join(f"    ({bytes_of(label)}, {n})" for label, n in labels) + "\n  ]\n\n"
    data += ("-- The character of each byte from 0x80 on, for each single-byte encoding in turn: 128 numbers each. 0 is a\n"
             "-- byte that the encoding doesn't have.\nunfoldable pub singles : List ℕ\nsingles = [\n")
    data += lines([f"0x{v:04X}" for _, table in single for v in table]) + "\n  ]\n"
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
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    files, encodings, labels = make(pathlib.Path(sys.argv[1]))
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
