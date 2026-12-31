//! Exact input numbers: a pair, a `Fraction` and integers that `f64` cannot hold.

use ricemath_qinfo::{ExactNumber, Fraction};

#[test]
fn a_pair_and_a_fraction_read_to_the_same_number() {
    // Given the pair (1, 3) and the Fraction 1/3, when both are read, then they are equal.
    let pair = (1_i64, 3_i64).to_fraction();
    let third = Fraction::new(1, 3);
    assert!(pair.is_some());
    assert_eq!(pair, third);
    assert_eq!(pair, Fraction::new(1, 3));
}

#[test]
fn an_integer_that_f64_cannot_hold_is_refused() {
    // Given the integer 2^53 + 1, when it is changed to f64, then the result is an error and not a rounded number.
    let x = 9_007_199_254_740_993_i64;
    assert_eq!(x.to_f64(), None);
    assert_eq!(
        (9_007_199_254_740_992_i64).to_f64(),
        Some(9_007_199_254_740_992.0)
    );
}
