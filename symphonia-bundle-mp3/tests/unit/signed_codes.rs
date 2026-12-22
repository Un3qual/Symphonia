use super::*;
use symphonia_core::io::{BitReaderLtr, ReadBitsLtr};

fn lookup(book: &Codebook<Entry16x16>, code: u32, len: u8) -> u16 {
    let bytes = (code << (32 - len)).to_be_bytes();
    let (value, consumed) = BitReaderLtr::new(&bytes).read_codebook(book).unwrap();
    assert_eq!(consumed, u32::from(len));
    value
}

#[test]
fn all_pair_signs_and_escape_boundaries() {
    for (index, table) in MPEG_TABLES.iter().enumerate() {
        for (i, (&code, &len)) in table.codes.iter().zip(table.lens).enumerate() {
            let book = &CODEBOOK_TABLES[index];
            let x = i as u16 / table.wrap;
            let y = i as u16 % table.wrap;
            let magnitudes = x << 4 | y;
            if index >= 16 && (x == 15 || y == 15) {
                assert_eq!(lookup(book, code, len), magnitudes | ESCAPE);
                continue;
            }
            for negative_x in [false, true] {
                for negative_y in [false, true] {
                    let (mut bits, mut width, mut expected) = (code, len, magnitudes);
                    for (v, negative, mask) in [(x, negative_x, NEG_X), (y, negative_y, NEG_Y)] {
                        if v != 0 {
                            bits = bits << 1 | u32::from(negative);
                            width += 1;
                            if negative {
                                expected |= mask;
                            }
                        }
                    }
                    assert_eq!(lookup(book, bits, width), expected);
                }
            }
        }
    }
}

#[test]
fn all_signed_count1_quads() {
    for (index, (codes, lens)) in
        [(MPEG_QUADS_CODES_A, MPEG_QUADS_BITS_A), (MPEG_QUADS_CODES_B, MPEG_QUADS_BITS_B)]
            .into_iter()
            .enumerate()
    {
        for mut trits in 0..81 {
            let (mut mask, mut suffix, mut count) = (0, 0, 0);
            let mut expected = [0; 4];
            for sample in &mut expected {
                *sample = trits % 3 - 1;
                trits /= 3;
                mask = mask << 1 | usize::from(*sample != 0);
                if *sample != 0 {
                    suffix = suffix << 1 | u32::from(*sample < 0);
                    count += 1;
                }
            }
            let v = lookup(
                &QUADS_CODEBOOK_TABLE[index],
                codes[mask] << count | suffix,
                lens[mask] + count,
            );
            assert_eq!(expected, std::array::from_fn(|j| ((v << (4 * j)) as i16) >> 12));
        }
    }
}
