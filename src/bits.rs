//! Helper utilities for dealing with 32-bit words, bit fields, etc.

/// Extracts the bit field bounded (inclusively) by the range `[hi:lo]`
///
/// # Examples
///
/// ```
/// use rv32i::bits::field;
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
/// We return the value as a raw u32 container despite the fact it in theory contains a signed
/// value.
#[must_use]
pub fn sext(value: u32, width:u32) -> u32 {
    assert!(width > 0, "width {width} will cause the shift distance (32 - {width}) to overflow");
    assert!(width < 33, "width {width} will cause the shift distance (32 - {width}) to underflow");
    // Shift left to the end of the container, then arithmetic shift back to spread the sign bit
    let distance = 32u32 - width;
    let signed = value << distance as i32;
    signed >> distance
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORD: u32 = 0xDEAD_BEEF;

    #[test]
    fn known_fields() {
        // (hi, lo, expected)
        let cases = [
            (2, 0, 0x7),
            (3, 0, 0xF),
            (7, 0, 0xEF),
            (11, 4, 0xEE),
            (15, 8, 0xBE),
            (31, 16, 0xDEAD),
            (15, 0, 0xBEEF),
            (31,28, 0xD),
        ];
        for (hi, lo, expected) in cases {
            assert_eq!(field(WORD, hi, lo), expected, "field [{hi}:{lo}]");
        }
    }
    
    #[test]
    fn single_bits() {
        assert_eq!(field(WORD, 0, 0), 1);
        assert_eq!(field(WORD, 4, 4), 0);
        assert_eq!(field(WORD, 31, 31), 1);
    }

    #[test]
    fn full_width_returns_the_value() {
        assert_eq!(field(WORD, 31, 0), WORD);
        assert_eq!(field(0, 31, 0), 0);
    }

    #[test]
    fn fields_from_all_ones_are_mask_width_of_ones() {
        for width in 1..=32 {
            // 1u32 << width=32 would overflow so we ensure u64 before re-casting to u32
            let expected = ((1u64 << width) - 1) as u32;
            assert_eq!(field(u32::MAX, width - 1, 0), expected, "width {width}");
        }
    }
}
