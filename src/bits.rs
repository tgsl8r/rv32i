//! Helper utilities for dealing with 32-bit words, bit fields, etc.

/// Extracts the bit field bounded (inclusively) by the range `[hi:lo]`
///
/// # Examples
///
/// ```
/// # use rv32i::bits::field;
///
/// assert_eq!(field(0xDEAD_BEEF, 15, 8), 0xBE);
/// assert_eq!(field(0xDEAD_BEEF, 31, 16), 0xDEAD);
/// assert_eq!(field(0xDEAD_BEEF, 15, 0), 0xBEEF);
/// assert_eq!(field(0xDEAD_BEEF, 31, 0), 0xDEAD_BEEF);
/// ```
///
/// # Panics
///
/// Panics if `hi` > 31 or `lo` > `hi`. All callers should be bounded
/// by these restrictions so a deviation is always a bug in calling code.
#[must_use]
pub fn field(value: u32, hi: u32, lo: u32) -> u32 {
    assert!(hi < 32, "hi must be < 32; got {hi}");
    assert!(lo <= hi, "lo must be < hi; got lo: {lo}, hi: {hi}");
    // THe resulting field will be `hi - lo + 1` bits wide
    let mask = u32::MAX >> (31 - (hi - lo));
    // Shift the field down to bit 0 and apply the width mask
    (value >> lo) & mask
}

/// Extends a signed value of width < 32 into a 32 bit container.
/// We return the value as a raw u32 container despite the fact it in theory
/// contains a signed value.
///
/// # Panics
///
/// Panics if `width` < 1 or `width` > 32. Outside these bounds the shift
/// distance calculation will over or underflow.
#[must_use]
pub fn sext(value: u32, width: u32) -> u32 {
    assert!(
        width > 0,
        "width {width} will cause the shift distance (32 - {width}) to overflow"
    );
    assert!(
        width < 33,
        "width {width} will cause the shift distance (32 - {width}) to underflow"
    );
    // Shift left to the end of the container, then arithmetic shift back to
    // spread the sign bit
    let distance = 32u32 - width;
    let signed = (value << distance) as i32;
    (signed >> distance) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORD: u32 = 0xDEAD_BEEF;

    #[test]
    fn field_known_fields() {
        // (hi, lo, expected)
        let cases = [
            (2, 0, 0x7),
            (3, 0, 0xF),
            (7, 0, 0xEF),
            (11, 4, 0xEE),
            (15, 8, 0xBE),
            (31, 16, 0xDEAD),
            (15, 0, 0xBEEF),
            (31, 28, 0xD),
        ];
        for (hi, lo, expected) in cases {
            assert_eq!(field(WORD, hi, lo), expected, "field [{hi}:{lo}]");
        }
    }

    #[test]
    fn field_single_bits() {
        assert_eq!(field(WORD, 0, 0), 1);
        assert_eq!(field(WORD, 4, 4), 0);
        assert_eq!(field(WORD, 31, 31), 1);
    }

    #[test]
    fn field_full_width_returns_the_value() {
        assert_eq!(field(WORD, 31, 0), WORD);
        assert_eq!(field(0, 31, 0), 0);
    }

    #[test]
    fn field_from_all_ones_are_mask_width_of_ones() {
        for width in 1..=32 {
            // 1u32 << width=32 would overflow so we ensure u64 before
            // re-casting to u32
            let expected = ((1u64 << width) - 1) as u32;
            assert_eq!(field(u32::MAX, width - 1, 0), expected, "width {width}");
        }
    }
    #[test]
    #[should_panic(expected = "hi must be < 32; got 32")]
    fn field_hi_above_31_panics() {
        let _ = field(1, 32, 0);
    }

    #[test]
    #[should_panic(expected = "lo must be < hi; got lo: 8, hi: 4")]
    fn field_lo_above_hi_panics() {
        let _ = field(1, 4, 8);
    }

    #[test]
    fn sext_known_values() {
        // (value, width, expected)
        let cases = [
            (0, 1, 0),
            (1, 1, 0xFFFF_FFFF),
            (0x7F, 8, 0x0000_007F),
            (0x80, 8, 0xFFFF_FF80),
            (0x000, 12, 0x0000_0000),
            (0x7FF, 12, 0x0000_07FF),
            (0x800, 12, 0xFFFF_F800),
            (0xFFF, 12, 0xFFFF_FFFF),
            // Bits above the width must be ignored
            (0xFFFF_F001, 12, 0x0000_0001),
            (0x0000_1800, 12, 0xFFFF_F800),
            // Full width is the identity
            (WORD, 32, WORD),
        ];
        for (value, width, expected) in cases {
            assert_eq!(sext(value, width), expected, "sext({value:#x}, {width})");
        }
    }

    #[test]
    fn sext_keeps_low_bits_and_produces_correct_width_result() {
        for width in 1..=32u32 {
            for value in [0, 1, 0x7FFF_FFFF, 0x8000_0000, WORD, u32::MAX] {
                let result = sext(value, width);

                // actual value (bottom `width` bits) is the same
                assert_eq!(
                    field(result, width - 1, 0),
                    field(value, width - 1, 0),
                    "width {width}, value {value:#x}"
                );

                // The result value (signed) has width `width`
                // do this arithmetic in 64 bits so cases don't overflow
                let min = -(1i64 << (width - 1));
                let max = (1i64 << (width - 1)) - 1;
                let signed = i64::from(result as i32);
                assert!(
                    (min..=max).contains(&signed),
                    "width {width}, value {value:#x}: result {signed} outside {min}..={max}"
                );
            }
        }
    }

    #[test]
    #[should_panic(expected = "width 0 will cause the shift distance (32 - 0) to overflow")]
    fn sext_width_zero_panics() {
        let _ = sext(1, 0);
    }

    #[test]
    #[should_panic(expected = "width 33 will cause the shift distance (32 - 33) to underflow")]
    fn sext_width_above_32_panics() {
        let _ = sext(1, 33);
    }
}
