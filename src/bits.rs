//! Helper utilities for dealing with 32-bit words, bit fields, etc.

/// Extracts the bit field bounded (inclusively) by the range `[hi:lo]`
///
/// # Examples
///
/// # Panics
///
/// Panics if `hi` > 31 or `lo` > `hi`. All callers should be bounded 
/// by these restrictions so a deviation is always a bug in calling code.
#[must_use]
pub fn field(value:u32, hi: u32, lo:u32) -> u32 {
    assert!(hi < 32, "hi must be < 32; got {hi}");
    assert!(lo <= hi, "lo must be < hi; got lo: {lo}, hi: {hi}");
    // THe resulting field will be `hi - lo + 1` bits wide
    let mask = u32::MAX >> (31 - (hi - lo));
    // Shift the field down to bit 0 and apply the width mask
    (value >> lo) & mask
}
