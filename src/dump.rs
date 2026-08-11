//! Rendering of hex dump rows.

use std::fmt::Write as _;

use crate::args::Options;

/// Number of hex digits used for the offset column.
pub fn offset_digits(base: u64, len: usize) -> usize {
    let last = base.saturating_add(len as u64);
    let mut digits = 8;
    while digits < 16 && last >> (digits * 4) != 0 {
        digits += 1;
    }
    digits
}

/// Width in characters of a full hex column for the given layout.
pub fn hex_column_width(width: usize, group: usize) -> usize {
    if width == 0 {
        return 0;
    }
    let separators = width - 1;
    let gaps = if group > 1 { (width - 1) / group } else { 0 };
    width * 2 + separators + gaps
}

fn hex_column(bytes: &[u8], group: usize) -> String {
    let mut out = String::with_capacity(bytes.len() * 3);
    for (index, byte) in bytes.iter().enumerate() {
        if index > 0 {
            out.push(' ');
            if group > 1 && index % group == 0 {
                out.push(' ');
            }
        }
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// Printable rendering of a byte run; anything outside 0x20..=0x7e becomes a dot.
pub fn ascii_column(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| {
            if (0x20..=0x7e).contains(byte) {
                *byte as char
            } else {
                '.'
            }
        })
        .collect()
}

/// Render one row, padding the hex column so the ASCII gutter stays aligned.
pub fn format_row(offset: u64, bytes: &[u8], opts: &Options, digits: usize) -> String {
    let mut line = format!("{offset:0width$x}", width = digits);
    line.push_str("  ");
    let hex = hex_column(bytes, opts.group);
    line.push_str(&hex);
    let pad = hex_column_width(opts.width, opts.group).saturating_sub(hex.len());
    line.push_str(&" ".repeat(pad));
    if opts.show_ascii {
        line.push_str("  |");
        line.push_str(&ascii_column(bytes));
        line.push('|');
    }
    line
}

/// Render every row of `bytes`, starting at absolute offset `base`.
pub fn dump(bytes: &[u8], opts: &Options, base: u64) -> String {
    let digits = offset_digits(base, bytes.len());
    let mut out = String::new();
    let mut cursor = 0;
    while cursor < bytes.len() {
        let end = (cursor + opts.width).min(bytes.len());
        let row = format_row(base + cursor as u64, &bytes[cursor..end], opts, digits);
        out.push_str(&row);
        out.push('\n');
        cursor = end;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts() -> Options {
        Options {
            path: "sample.bin".to_string(),
            width: 16,
            skip: 0,
            group: 8,
            show_ascii: true,
        }
    }

    #[test]
    fn renders_a_full_row() {
        let bytes: Vec<u8> = (0..16).collect();
        assert_eq!(
            format_row(0, &bytes, &opts(), 8),
            "00000000  00 01 02 03 04 05 06 07  08 09 0a 0b 0c 0d 0e 0f  |................|"
        );
    }

    #[test]
    fn pads_the_final_short_row() {
        let full = format_row(0, &[0u8; 16], &opts(), 8);
        let short = format_row(0, &[0u8; 5], &opts(), 8);
        assert_eq!(full.find('|'), short.find('|'));
        assert!(short.ends_with("|.....|"));
    }

    #[test]
    fn hides_the_gutter_on_request() {
        let layout = Options { show_ascii: false, ..opts() };
        let line = format_row(0, b"ABCD", &layout, 8);
        assert_eq!(line.trim_end(), "00000000  41 42 43 44");
    }

    #[test]
    fn maps_non_printable_bytes_to_dots() {
        assert_eq!(ascii_column(&[0x00, 0x20, 0x41, 0x7e, 0x7f]), ". A~.");
    }

    #[test]
    fn dump_emits_one_line_per_row() {
        let layout = Options { width: 4, ..opts() };
        let text = dump(b"abcdefghij", &layout, 0);
        assert_eq!(text.lines().count(), 3);
        assert!(text.starts_with("00000000  61 62 63 64  |abcd|"));
    }

    #[test]
    fn widens_offsets_beyond_32_bits() {
        assert_eq!(offset_digits(0, 16), 8);
        assert_eq!(offset_digits(0x1_0000_0000, 16), 9);
    }
}
