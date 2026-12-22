use super::*;
use symphonia_core::io::{BitReaderLtr, FiniteBitStream};

#[test]
fn all_non_escape_unsigned_pairs_consume_only_their_own_signs() {
    for (index, radix) in [(6, 8i32), (7, 8), (8, 13), (9, 13)] {
        let table = &SPECTRUM_TABLES[index];
        for x in (1 - radix)..radix {
            for y in (1 - radix)..radix {
                let i = x.unsigned_abs() * radix as u32 + y.unsigned_abs();
                let mut code = table.codes[i as usize];
                let mut len = table.lens[i as usize];
                for v in [x, y] {
                    if v != 0 {
                        code = code << 1 | u32::from(v < 0);
                        len += 1;
                    }
                }
                let bytes = (code << (32 - len)).to_be_bytes();
                let mut bs = BitReaderLtr::new(&bytes);
                let (a, b) = PAIRS[index - 4].read_dequant(&mut bs).unwrap();
                let dequant =
                    |v: i32| (v.signum() as f32 * iquant(v.unsigned_abs() as usize)).to_bits();
                assert_eq!((a.to_bits(), b.to_bits()), (dequant(x), dequant(y)));
                assert_eq!(bs.bits_left(), 32 - u64::from(len));
            }
        }
    }
}
