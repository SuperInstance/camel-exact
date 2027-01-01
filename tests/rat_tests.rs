//! Exact rational arithmetic tests for `camel-exact`.
//!
//! These tests call `Rat::to_canonical_string`, which needs the `alloc`
//! feature. Default `std` enables `alloc`. A `--no-default-features` build
//! without `alloc` skips this file.

#![cfg(feature = "alloc")]

use camel_exact::{ExactError, Rat};

#[test]
fn normalization() {
    let a = Rat::new(2, 4).unwrap();
    assert_eq!(a.to_canonical_string(), "1/2");
    let b = Rat::new(-2, -4).unwrap();
    assert_eq!(b, a);
    let z = Rat::new(0, 5).unwrap();
    assert_eq!(z.to_canonical_string(), "0/1");
    assert!(z.is_zero());
    let neg = Rat::new(1, -2).unwrap();
    assert_eq!(neg.to_canonical_string(), "-1/2");
    assert!(neg.is_neg());
    assert!(Rat::new(3, 7).unwrap().is_pos());
}

#[test]
fn checked_ops() {
    let a = Rat::new(1, 3).unwrap();
    let b = Rat::new(1, 6).unwrap();
    assert_eq!(a.add(b).unwrap().to_canonical_string(), "1/2");
    assert_eq!(a.sub(b).unwrap().to_canonical_string(), "1/6");
    assert_eq!(a.mul(b).unwrap().to_canonical_string(), "1/18");
    assert_eq!(a.div(b).unwrap().to_canonical_string(), "2/1");
    // Multiplication stays normalized (cross-cancellation, no common factor left).
    let x = Rat::new(6, 35).unwrap();
    let y = Rat::new(10, 9).unwrap();
    let p = x.mul(y).unwrap();
    assert_eq!(p.to_canonical_string(), "4/21");
}

#[test]
fn div_by_zero() {
    let a = Rat::from_int(1);
    assert_eq!(a.div(Rat::from_int(0)), Err(ExactError::ZeroDenominator));
}

#[test]
fn overflow_is_reported() {
    let big = Rat::from_int(i128::MAX);
    assert!(big.add(Rat::from_int(1)).is_err());
    assert!(Rat::from_int(i128::MAX / 2).mul(Rat::from_int(2)).is_ok());
    assert!(Rat::from_int(i128::MAX).mul(Rat::from_int(2)).is_err());
}

#[test]
fn canonical_parse_accepts() {
    assert_eq!(
        Rat::parse_canonical("3/1").unwrap().to_canonical_string(),
        "3/1"
    );
    assert_eq!(
        Rat::parse_canonical("-5/2").unwrap().to_canonical_string(),
        "-5/2"
    );
    assert_eq!(
        Rat::parse_canonical("0/1").unwrap().to_canonical_string(),
        "0/1"
    );
    assert_eq!(
        Rat::parse_canonical("7/3").unwrap().to_canonical_string(),
        "7/3"
    );
}

#[test]
fn canonical_parse_rejects() {
    for bad in [
        "2/4",   // not reduced
        "1",     // missing denominator
        "+1/1",  // plus sign
        "01/1",  // leading zero
        "1/01",  // leading zero denominator
        "1/-2",  // sign on denominator
        "0/2",   // zero with denominator != 1
        "1/0",   // zero denominator
        "-0/1",  // negative zero
        "",      // empty
        "a/b",   // non-digit
        "1//2",  // double slash
        "1/2 ",  // trailing space
        " 1/2",  // leading space
        "1/2/3", // extra slash
    ] {
        assert_eq!(
            Rat::parse_canonical(bad),
            Err(ExactError::Malformed),
            "expected Malformed for '{}'",
            bad
        );
    }
}

#[test]
fn ordering() {
    let a = Rat::new(-1, 2).unwrap();
    let b = Rat::new(1, 3).unwrap();
    let c = Rat::new(1, 2).unwrap();
    assert!(a < b && b < c);
    assert_eq!(Rat::new(2, 4).unwrap(), Rat::new(-3, -6).unwrap());
    // Cross-denominator comparison without a common denominator first.
    assert!(Rat::new(1000000000, 999999999).unwrap() > Rat::from_int(1));
    assert!(Rat::new(-1000000000, 999999999).unwrap() < Rat::from_int(-1));
}

#[test]
fn roundtrip_string_parse() {
    for s in ["0/1", "1/1", "-1/1", "3/7", "-123456789/1000000000"] {
        let r = Rat::parse_canonical(s).unwrap();
        assert_eq!(r.to_canonical_string(), s);
        assert_eq!(Rat::parse_canonical(&r.to_canonical_string()), Ok(r));
    }
}
