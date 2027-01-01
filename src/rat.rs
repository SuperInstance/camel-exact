//! Checked exact rational numbers.

use core::cmp::Ordering;
use core::fmt;

#[cfg(feature = "alloc")]
use alloc::format;
#[cfg(feature = "alloc")]
use alloc::string::String;
#[cfg(feature = "alloc")]
use alloc::vec::Vec;

/// Errors returned by exact rational and geometric operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExactError {
    /// A denominator was zero.
    ZeroDenominator,
    /// A checked integer operation exceeded the supported range.
    Overflow,
    /// A textual value was not a canonical rational.
    Malformed,
}

impl fmt::Display for ExactError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            ExactError::ZeroDenominator => "zero denominator",
            ExactError::Overflow => "arithmetic overflow",
            ExactError::Malformed => "malformed canonical rational",
        };
        f.write_str(msg)
    }
}

#[cfg(feature = "std")]
impl std::error::Error for ExactError {}

/// Greatest common divisor of two unsigned integers. `gcd(0, 0) = 0`.
fn gcd_u128(a: u128, b: u128) -> u128 {
    if a <= u64::MAX as u128 && b <= u64::MAX as u128 {
        let mut x = a as u64;
        let mut y = b as u64;
        while y != 0 {
            let r = x % y;
            x = y;
            y = r;
        }
        x as u128
    } else {
        let mut x = a;
        let mut y = b;
        while y != 0 {
            let r = x % y;
            x = y;
            y = r;
        }
        x
    }
}

/// Normalize a fraction with positive denominator `den > 0`.
fn normalize(mut num: i128, mut den: i128) -> Result<Rat, ExactError> {
    if den == 0 {
        return Err(ExactError::ZeroDenominator);
    }
    if den < 0 {
        num = num.checked_neg().ok_or(ExactError::Overflow)?;
        den = den.checked_neg().ok_or(ExactError::Overflow)?;
    }
    if num == 0 {
        return Ok(Rat { num: 0, den: 1 });
    }
    let g = gcd_u128(num.unsigned_abs(), den as u128);
    // `g` divides the positive `den`, so it fits in i128.
    let g_i = g as i128;
    Ok(Rat {
        num: num / g_i,
        den: den / g_i,
    })
}

/// Compare two non-negative fractions `p/q` and `r/s` (`q, s > 0`) exactly.
fn cmp_abs_frac(mut p: u128, mut q: u128, mut r: u128, mut s: u128) -> Ordering {
    let mut rev = false;
    loop {
        let a = p / q;
        let b = r / s;
        if a != b {
            let o = a.cmp(&b);
            return if rev { o.reverse() } else { o };
        }
        p -= a * q;
        r -= b * s;
        if p == 0 && r == 0 {
            return Ordering::Equal;
        }
        if p == 0 {
            return if rev {
                Ordering::Greater
            } else {
                Ordering::Less
            };
        }
        if r == 0 {
            return if rev {
                Ordering::Less
            } else {
                Ordering::Greater
            };
        }
        core::mem::swap(&mut p, &mut q);
        core::mem::swap(&mut r, &mut s);
        rev = !rev;
    }
}

/// Append the decimal digits of a non-negative `u128` to `out`.
#[cfg(feature = "alloc")]
fn write_u128_decimal(out: &mut Vec<u8>, v: u128) {
    let mut buf = [0u8; 40];
    let mut i = buf.len();
    let mut v = v;
    loop {
        i -= 1;
        buf[i] = b'0' + (v % 10) as u8;
        v /= 10;
        if v == 0 {
            break;
        }
    }
    out.extend_from_slice(&buf[i..]);
}

/// An exact rational number in normalized form: `den > 0`, `gcd(|num|, den) = 1`,
/// and zero is always `0/1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rat {
    num: i128,
    den: i128,
}

impl Rat {
    /// Construct a normalized rational. Fails on a zero denominator or overflow
    /// while normalizing the sign.
    pub fn new(num: i128, den: i128) -> Result<Rat, ExactError> {
        normalize(num, den)
    }

    /// Construct an integer rational `n/1`.
    pub const fn from_int(n: i128) -> Rat {
        Rat { num: n, den: 1 }
    }

    /// Numerator of the normalized rational.
    pub const fn num(&self) -> i128 {
        self.num
    }

    /// Denominator of the normalized rational (always positive).
    pub const fn den(&self) -> i128 {
        self.den
    }

    /// True iff the rational is zero.
    pub const fn is_zero(&self) -> bool {
        self.num == 0
    }

    /// True iff the rational is strictly negative.
    pub const fn is_neg(&self) -> bool {
        self.num < 0
    }

    /// True iff the rational is strictly positive.
    pub const fn is_pos(&self) -> bool {
        self.num > 0
    }

    /// Checked addition. Zero operands are returned unchanged.
    // The P1 API contract fixes these names (`add/sub/mul/div -> Result<Rat, ExactError>`);
    // the checked Result signature intentionally differs from `std::ops`.
    #[allow(clippy::should_implement_trait)]
    pub fn add(self, rhs: Rat) -> Result<Rat, ExactError> {
        if self.num == 0 {
            return Ok(rhs);
        }
        if rhs.num == 0 {
            return Ok(self);
        }
        if self.den == 1 && rhs.den == 1 {
            let num = self.num.checked_add(rhs.num).ok_or(ExactError::Overflow)?;
            return Ok(Rat { num, den: 1 });
        }
        if self.den == rhs.den {
            let num = self.num.checked_add(rhs.num).ok_or(ExactError::Overflow)?;
            return normalize(num, self.den);
        }
        let g = gcd_u128(self.den as u128, rhs.den as u128) as i128;
        let b1 = self.den / g;
        let d1 = rhs.den / g;
        let n1 = self.num.checked_mul(d1).ok_or(ExactError::Overflow)?;
        let n2 = rhs.num.checked_mul(b1).ok_or(ExactError::Overflow)?;
        let num = n1.checked_add(n2).ok_or(ExactError::Overflow)?;
        if num == 0 {
            return Ok(Rat { num: 0, den: 1 });
        }
        let g2 = gcd_u128(num.unsigned_abs(), g as u128) as i128;
        let d2 = rhs.den / g2;
        let den = b1.checked_mul(d2).ok_or(ExactError::Overflow)?;
        Ok(Rat { num: num / g2, den })
    }

    /// Checked subtraction.
    // The P1 API contract fixes these names (`add/sub/mul/div -> Result<Rat, ExactError>`);
    // the checked Result signature intentionally differs from `std::ops`.
    #[allow(clippy::should_implement_trait)]
    pub fn sub(self, rhs: Rat) -> Result<Rat, ExactError> {
        let neg = rhs.num.checked_neg().ok_or(ExactError::Overflow)?;
        self.add(Rat {
            num: neg,
            den: rhs.den,
        })
    }

    /// Checked multiplication with cross-cancellation before multiplying.
    // The P1 API contract fixes these names (`add/sub/mul/div -> Result<Rat, ExactError>`);
    // the checked Result signature intentionally differs from `std::ops`.
    #[allow(clippy::should_implement_trait)]
    pub fn mul(self, rhs: Rat) -> Result<Rat, ExactError> {
        if self.num == 0 || rhs.num == 0 {
            return Ok(Rat { num: 0, den: 1 });
        }
        if self.den == 1 && rhs.den == 1 {
            let num = self.num.checked_mul(rhs.num).ok_or(ExactError::Overflow)?;
            return Ok(Rat { num, den: 1 });
        }
        let g1 = gcd_u128(self.num.unsigned_abs(), rhs.den as u128) as i128;
        let g2 = gcd_u128(rhs.num.unsigned_abs(), self.den as u128) as i128;
        let a = self.num / g1;
        let d = rhs.den / g1;
        let c = rhs.num / g2;
        let b = self.den / g2;
        let num = a.checked_mul(c).ok_or(ExactError::Overflow)?;
        let den = b.checked_mul(d).ok_or(ExactError::Overflow)?;
        Ok(Rat { num, den })
    }

    /// Checked division. Dividing by zero returns [`ExactError::ZeroDenominator`].
    // The P1 API contract fixes these names (`add/sub/mul/div -> Result<Rat, ExactError>`);
    // the checked Result signature intentionally differs from `std::ops`.
    #[allow(clippy::should_implement_trait)]
    pub fn div(self, rhs: Rat) -> Result<Rat, ExactError> {
        if rhs.num == 0 {
            return Err(ExactError::ZeroDenominator);
        }
        if self.num == 0 {
            return Ok(Rat { num: 0, den: 1 });
        }
        let recip = normalize(rhs.den, rhs.num)?;
        self.mul(recip)
    }

    /// Canonical textual form `p/q` (always with a denominator).
    ///
    /// Available with the `alloc` feature (enabled by default through `std`).
    #[cfg(feature = "alloc")]
    pub fn to_canonical_string(&self) -> String {
        format!("{}/{}", self.num, self.den)
    }

    /// Append the canonical textual form to `out` without intermediate
    /// allocation (used by the canonical encoder on the latency path).
    ///
    /// Available with the `alloc` feature (enabled by default through `std`).
    #[cfg(feature = "alloc")]
    pub fn write_canonical(&self, out: &mut Vec<u8>) {
        if self.num < 0 {
            out.push(b'-');
        }
        write_u128_decimal(out, self.num.unsigned_abs());
        out.push(b'/');
        write_u128_decimal(out, self.den as u128);
    }

    /// Parse a canonical rational `p/q`.
    ///
    /// Rejects `2/4`, `1`, `+1/1`, `01/1`, `1/-2`, `0/2`, `1/0` and `-0/1`
    /// as [`ExactError::Malformed`]. Values that exceed the `i128` range while
    /// being syntactically canonical return [`ExactError::Overflow`].
    pub fn parse_canonical(s: &str) -> Result<Rat, ExactError> {
        let (p_str, q_str) = s.split_once('/').ok_or(ExactError::Malformed)?;
        if q_str.contains('/') {
            return Err(ExactError::Malformed);
        }
        let (neg, digits) = match p_str.strip_prefix('-') {
            Some(d) => (true, d),
            None => (false, p_str),
        };
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return Err(ExactError::Malformed);
        }
        if digits.len() > 1 && digits.starts_with('0') {
            return Err(ExactError::Malformed);
        }
        if neg && digits == "0" {
            return Err(ExactError::Malformed);
        }
        if q_str.is_empty() || !q_str.bytes().all(|b| b.is_ascii_digit()) {
            return Err(ExactError::Malformed);
        }
        if q_str.len() > 1 && q_str.starts_with('0') {
            return Err(ExactError::Malformed);
        }
        if q_str == "0" {
            return Err(ExactError::Malformed);
        }
        if digits == "0" && q_str != "1" {
            return Err(ExactError::Malformed);
        }
        let q: i128 = q_str.parse().map_err(|_| ExactError::Overflow)?;
        let p: i128 = p_str.parse().map_err(|_| ExactError::Overflow)?;
        let g = gcd_u128(p.unsigned_abs(), q as u128);
        if g != 1 {
            return Err(ExactError::Malformed);
        }
        Ok(Rat { num: p, den: q })
    }
}

impl fmt::Display for Rat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.num, self.den)
    }
}

impl PartialOrd for Rat {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Rat {
    fn cmp(&self, other: &Self) -> Ordering {
        if self.den == other.den {
            return self.num.cmp(&other.num);
        }
        let sa = self.num.signum();
        let sb = other.num.signum();
        if sa != sb {
            return sa.cmp(&sb);
        }
        if sa == 0 {
            return Ordering::Equal;
        }
        match (
            self.num.checked_mul(other.den),
            other.num.checked_mul(self.den),
        ) {
            (Some(l), Some(r)) => l.cmp(&r),
            _ => {
                let ord = cmp_abs_frac(
                    self.num.unsigned_abs(),
                    self.den as u128,
                    other.num.unsigned_abs(),
                    other.den as u128,
                );
                if sa < 0 {
                    ord.reverse()
                } else {
                    ord
                }
            }
        }
    }
}
