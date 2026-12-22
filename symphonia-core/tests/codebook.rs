use symphonia_core::io::{
    BitReaderLtr, BitReaderRtl, FiniteBitStream, ReadBitsLtr, ReadBitsRtl,
    vlc::{BitOrder, Codebook, CodebookBuilder, Entry16x16},
};

// 1, 01, 001, …, with an all-zero terminal code. Long symbols span several
// ten-bit lookup blocks, ending in a shorter leaf block.
fn unary_book(depth: u8, order: BitOrder) -> Codebook<Entry16x16> {
    let mut codes = vec![1; usize::from(depth)];
    codes.push(0);
    let lengths: Vec<_> = (1..=depth).chain([depth]).collect();
    let values: Vec<_> = (0..=u16::from(depth)).collect();
    CodebookBuilder::new(order).bits_per_read(10).make(&codes, &lengths, &values).unwrap()
}

#[test]
fn variable_width_lookups_preserve_bit_order_and_position_across_refills() {
    for depth in [4, 10, 11, 25] {
        let forward = unary_book(depth, BitOrder::Verbatim);
        let reverse = unary_book(depth, BitOrder::Reverse);
        for padding in 0..8 {
            let mut bytes = [0u8; 64];
            let mut pos = padding;
            for zeros in 0..depth {
                pos += usize::from(zeros);
                bytes[pos / 8] |= 0x80 >> (pos % 8);
                pos += 1;
            }
            let reversed = bytes.map(u8::reverse_bits);
            let mut left = BitReaderLtr::new(&bytes);
            let mut right = BitReaderRtl::new(&reversed);
            left.ignore_bits(padding as u32).unwrap();
            right.ignore_bits(padding as u32).unwrap();
            for zeros in 0..=depth {
                let expected = (u16::from(zeros), u32::from((zeros + 1).min(depth)));
                assert_eq!(left.read_codebook(&forward).unwrap(), expected);
                assert_eq!(right.read_codebook(&reverse).unwrap(), expected);
            }
            let remaining = (bytes.len() * 8 - pos - usize::from(depth)) as u64;
            assert_eq!(left.bits_left(), remaining);
            assert_eq!(right.bits_left(), remaining);
        }
    }
}

#[test]
fn short_tail_can_end_with_a_short_code_but_never_supplies_missing_bits() {
    let book = unary_book(25, BitOrder::Verbatim);
    let mut complete = BitReaderLtr::new(&[1]);
    assert_eq!(complete.read_codebook(&book).unwrap(), (7, 8));
    assert_eq!(complete.bits_left(), 0);
    assert!(complete.read_codebook(&book).is_err());
    assert!(BitReaderLtr::new(&[0; 3]).read_codebook(&book).is_err());
}
