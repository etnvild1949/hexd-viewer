# hexd-viewer

`hexd` prints any file as a hex dump: an offset column, the raw bytes in
hexadecimal, and a printable ASCII gutter on the right. It is a single Rust
binary that depends on nothing outside the standard library.

## Quick start

```sh
cargo build --release
./target/release/hexd sample.bin --width 16
```

```text
00000000  00 01 02 03 04 05 06 07  08 09 0a 0b 0c 0d 0e 0f  |................|
00000010  41 42 43 44 45 46 47 48  49 4a 4b 4c 4d 4e 4f 50  |ABCDEFGHIJKLMNOP|
00000020  7b 22 6e 61 6d 65 22 3a  22 64 6e 73 22 7d 0a     |{"name":"dns"}.|
```

A path of `-` reads standard input, which keeps pipelines short:

```sh
head -c 64 /dev/urandom | hexd - --width 8 --no-ascii
```

## Options

| Flag | Value | Default | Meaning |
| --- | --- | --- | --- |
| `--width N` | 1..=64 | 16 | bytes rendered per line |
| `--skip N` | 0.. | 0 | byte offset where the dump starts |
| `--group N` | 1..=32 | 8 | bytes between visual gaps |
| `--no-ascii` | none | off | drop the ASCII gutter |
| `-h`, `--help` | none | off | print usage and exit |

`--skip` shifts both the first byte and the offset column, so addresses keep
pointing at the position inside the original file.

## Output format

Each row is `<offset>  <hex column>  |<ascii gutter>|`. The offset is at least
eight hex digits wide and grows past 32 bits for large files. Short final rows
are padded, so every gutter starts in the same column. Bytes outside
`0x20..=0x7e` appear as `.` in the gutter; the hex column always shows the
real value.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | dump written to standard output |
| 1 | input could not be read |
| 2 | unknown flag, bad value, or missing path |

## Tests

```sh
cargo test
```

Parsing tests live in `src/args.rs`, layout tests in `src/dump.rs`. The project
is released under the MIT license.

Source: https://github.com/etnvild1949/hexd-viewer
