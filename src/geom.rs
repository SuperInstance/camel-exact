//! Exact 2D geometric predicates built on checked rational arithmetic.

use crate::rat::{ExactError, Rat};

/// A point with exact rational coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Pt2 {
    /// X coordinate.
    pub x: Rat,
    /// Y coordinate.
    pub y: Rat,
}

impl Pt2 {
    /// Construct a point from two exact coordinates.
    pub const fn new(x: Rat, y: Rat) -> Pt2 {
        Pt2 { x, y }
    }
}

/// Result of testing a point against a polygon.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Containment {
    /// Strictly inside the polygon.
    Inside,
    /// Strictly outside the polygon.
    Outside,
    /// On a polygon edge or vertex.
    Boundary,
}

#[inline]
fn sign_i128(v: i128) -> i8 {
    if v > 0 {
        1
    } else if v < 0 {
        -1
    } else {
        0
    }
}

/// Sign of the exact difference `x - y` as an unreduced fraction.
fn sub_raw(x: Rat, y: Rat) -> Option<(i128, i128)> {
    let n1 = x.num().checked_mul(y.den())?;
    let n2 = y.num().checked_mul(x.den())?;
    let num = n1.checked_sub(n2)?;
    let den = x.den().checked_mul(y.den())?;
    Some((num, den))
}

fn orient_fast(a: Pt2, b: Pt2, c: Pt2) -> Option<i8> {
    let (dx1n, dx1d) = sub_raw(b.x, a.x)?;
    let (dy1n, dy1d) = sub_raw(b.y, a.y)?;
    let (dx2n, dx2d) = sub_raw(c.x, a.x)?;
    let (dy2n, dy2d) = sub_raw(c.y, a.y)?;
    let p = dx1n.checked_mul(dy2n)?;
    let q = dy1n.checked_mul(dx2n)?;
    let lhs = p.checked_mul(dy1d)?.checked_mul(dx2d)?;
    let rhs = q.checked_mul(dx1d)?.checked_mul(dy2d)?;
    let diff = lhs.checked_sub(rhs)?;
    Some(sign_i128(diff))
}

fn orient_reduced(a: Pt2, b: Pt2, c: Pt2) -> Result<i8, ExactError> {
    let dx1 = b.x.sub(a.x)?;
    let dy1 = b.y.sub(a.y)?;
    let dx2 = c.x.sub(a.x)?;
    let dy2 = c.y.sub(a.y)?;
    let cross = dx1.mul(dy2)?.sub(dy1.mul(dx2)?)?;
    Ok(if cross.is_pos() {
        1
    } else if cross.is_neg() {
        -1
    } else {
        0
    })
}

/// Sign of the cross product `(b - a) x (c - a)`: `1` for a left turn, `-1`
/// for a right turn, `0` iff the three points are collinear.
pub fn orient(a: Pt2, b: Pt2, c: Pt2) -> Result<i8, ExactError> {
    // Integer fast path: with all denominators 1 the cross product is a direct
    // i128 computation (7 checked ops instead of ~15). On overflow, fall through
    // to the general checked paths, which fail closed.
    if a.x.den() == 1
        && a.y.den() == 1
        && b.x.den() == 1
        && b.y.den() == 1
        && c.x.den() == 1
        && c.y.den() == 1
    {
        if let Some(s) = orient_integers(a, b, c) {
            return Ok(s);
        }
    }
    match orient_fast(a, b, c) {
        Some(s) => Ok(s),
        None => orient_reduced(a, b, c),
    }
}

fn orient_integers(a: Pt2, b: Pt2, c: Pt2) -> Option<i8> {
    let dx1 = b.x.num().checked_sub(a.x.num())?;
    let dy1 = b.y.num().checked_sub(a.y.num())?;
    let dx2 = c.x.num().checked_sub(a.x.num())?;
    let dy2 = c.y.num().checked_sub(a.y.num())?;
    let p = dx1.checked_mul(dy2)?;
    let q = dy1.checked_mul(dx2)?;
    let diff = p.checked_sub(q)?;
    Some(sign_i128(diff))
}

/// True iff coordinate `p` lies within the closed interval spanned by `a` and `b`
/// on one axis.
#[inline]
fn between(v: Rat, a: Rat, b: Rat) -> bool {
    if a <= b {
        v >= a && v <= b
    } else {
        v >= b && v <= a
    }
}

fn point_on_segment_known_collinear(p: Pt2, a: Pt2, b: Pt2) -> bool {
    between(p.x, a.x, b.x) && between(p.y, a.y, b.y)
}

/// True iff `p` lies on the closed segment `[a, b]`.
pub fn point_on_segment(p: Pt2, a: Pt2, b: Pt2) -> Result<bool, ExactError> {
    if a == b {
        return Ok(p == a);
    }
    if orient(a, b, p)? != 0 {
        return Ok(false);
    }
    Ok(point_on_segment_known_collinear(p, a, b))
}

/// True iff the closed segments `[a, b]` and `[c, d]` intersect or touch.
///
/// Endpoint touching and collinear overlap both count as intersecting. Degenerate
/// (zero-length) segments are handled as points.
pub fn segments_intersect(a: Pt2, b: Pt2, c: Pt2, d: Pt2) -> Result<bool, ExactError> {
    if a == b && c == d {
        return Ok(a == c);
    }
    if a == b {
        return point_on_segment(a, c, d);
    }
    if c == d {
        return point_on_segment(c, a, b);
    }
    let o1 = orient(a, b, c)?;
    let o2 = orient(a, b, d)?;
    let o3 = orient(c, d, a)?;
    let o4 = orient(c, d, b)?;
    if o1 == 0 && point_on_segment_known_collinear(c, a, b) {
        return Ok(true);
    }
    if o2 == 0 && point_on_segment_known_collinear(d, a, b) {
        return Ok(true);
    }
    if o3 == 0 && point_on_segment_known_collinear(a, c, d) {
        return Ok(true);
    }
    if o4 == 0 && point_on_segment_known_collinear(b, c, d) {
        return Ok(true);
    }
    let opposite_1 = (o1 > 0 && o2 < 0) || (o1 < 0 && o2 > 0);
    let opposite_2 = (o3 > 0 && o4 < 0) || (o3 < 0 && o4 > 0);
    Ok(opposite_1 && opposite_2)
}

/// Exact containment test for a point against a polygon ring.
///
/// Points on any edge or vertex return [`Containment::Boundary`]. The winding
/// number is computed with exact orientation tests, so no division is used.
pub fn point_in_polygon(p: Pt2, poly: &[Pt2]) -> Result<Containment, ExactError> {
    let n = poly.len();
    if n == 0 {
        return Ok(Containment::Outside);
    }
    if n == 1 {
        return Ok(if p == poly[0] {
            Containment::Boundary
        } else {
            Containment::Outside
        });
    }
    if n == 2 {
        let on = point_on_segment(p, poly[0], poly[1])? || point_on_segment(p, poly[1], poly[0])?;
        return Ok(if on {
            Containment::Boundary
        } else {
            Containment::Outside
        });
    }
    let mut winding: i32 = 0;
    for i in 0..n {
        let a = poly[i];
        let b = poly[(i + 1) % n];
        let o = orient(a, b, p)?;
        if o == 0 && point_on_segment_known_collinear(p, a, b) {
            return Ok(Containment::Boundary);
        }
        if a.y <= p.y {
            if b.y > p.y && o > 0 {
                winding += 1;
            }
        } else if b.y <= p.y && o < 0 {
            winding -= 1;
        }
    }
    Ok(if winding != 0 {
        Containment::Inside
    } else {
        Containment::Outside
    })
}

/// True iff the polygon ring is simple.
///
/// Rings are given without repeating the closing vertex. A ring is simple when
/// it has at least three vertices, no repeated vertex, non-adjacent edges do not
/// intersect or touch, and adjacent edges share only their common vertex (no
/// collinear fold-back or overlap).
pub fn polygon_is_simple(poly: &[Pt2]) -> Result<bool, ExactError> {
    let n = poly.len();
    if n < 3 {
        return Ok(false);
    }
    for i in 0..n {
        for j in (i + 1)..n {
            if poly[i] == poly[j] {
                return Ok(false);
            }
        }
    }
    for i in 0..n {
        let a = poly[i];
        let b = poly[(i + 1) % n];
        for j in (i + 1)..n {
            let c = poly[j];
            let d = poly[(j + 1) % n];
            let adjacent = j == i + 1 || (i == 0 && j == n - 1);
            if adjacent {
                let (prev, shared, next) = if j == i + 1 { (a, b, d) } else { (c, a, b) };
                if orient(prev, shared, next)? == 0
                    && (point_on_segment_known_collinear(prev, shared, next)
                        || point_on_segment_known_collinear(next, prev, shared))
                {
                    return Ok(false);
                }
            } else if segments_intersect(a, b, c, d)? {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

/// Sign of the polygon's signed area (shoelace): `1` counter-clockwise, `-1`
/// clockwise, `0` degenerate.
pub fn polygon_area_sign(poly: &[Pt2]) -> Result<i8, ExactError> {
    let n = poly.len();
    if n < 3 {
        return Ok(0);
    }
    let mut sum = Rat::from_int(0);
    for i in 0..n {
        let a = poly[i];
        let b = poly[(i + 1) % n];
        let term = a.x.mul(b.y)?.sub(a.y.mul(b.x)?)?;
        sum = sum.add(term)?;
    }
    Ok(if sum.is_pos() {
        1
    } else if sum.is_neg() {
        -1
    } else {
        0
    })
}
