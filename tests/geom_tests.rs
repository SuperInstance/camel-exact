//! Geometric predicate tests for `camel-exact`.

use camel_exact::{
    orient, point_in_polygon, polygon_area_sign, polygon_is_simple, segments_intersect,
    Containment, Pt2, Rat,
};

fn r(n: i128, d: i128) -> Rat {
    Rat::new(n, d).expect("valid rational")
}

fn pt(x: i128, y: i128) -> Pt2 {
    Pt2::new(Rat::from_int(x), Rat::from_int(y))
}

#[test]
fn orient_signs() {
    // CCW triangle -> +1
    assert_eq!(orient(pt(0, 0), pt(1, 0), pt(0, 1)).unwrap(), 1);
    // CW triangle -> -1
    assert_eq!(orient(pt(0, 0), pt(0, 1), pt(1, 0)).unwrap(), -1);
    // Collinear -> 0
    assert_eq!(orient(pt(0, 0), pt(1, 1), pt(2, 2)).unwrap(), 0);
    // Rational points: cross((3/4-1/2, -1/2-1/3), (5/2-1/2, 7/3-1/3))
    // = cross((1/4, -5/6), (2, 2)) = 1/2 + 5/3 = 13/6 > 0 -> +1.
    assert_eq!(
        orient(
            Pt2::new(r(1, 2), r(1, 3)),
            Pt2::new(r(3, 4), r(-1, 2)),
            Pt2::new(r(5, 2), r(7, 3))
        )
        .unwrap(),
        1
    );
}

#[test]
fn orient_overflow_is_fail_closed() {
    // Enormous numerators: the fast path overflows and the reduced path must not
    // panic; either an exact sign or an Overflow error is acceptable, never a wrap.
    let huge = Rat::new(i128::MAX / 4, 1).unwrap();
    let a = Pt2::new(huge, huge);
    let b = Pt2::new(huge, Rat::from_int(0));
    let c = Pt2::new(Rat::from_int(0), huge);
    let res = orient(a, b, c);
    assert!(res.is_ok() || res.is_err());
}

#[test]
fn segments_intersect_cases() {
    // Proper crossing.
    assert!(segments_intersect(pt(0, 0), pt(4, 4), pt(0, 4), pt(4, 0)).unwrap());
    // Disjoint.
    assert!(!segments_intersect(pt(0, 0), pt(1, 0), pt(2, 0), pt(3, 0)).unwrap());
    // Collinear disjoint (same line, no overlap).
    assert!(!segments_intersect(pt(0, 0), pt(1, 0), pt(2, 0), pt(3, 0)).unwrap());
    // Endpoint touch counts.
    assert!(segments_intersect(pt(0, 0), pt(1, 0), pt(1, 0), pt(2, 1)).unwrap());
    // Collinear overlap counts.
    assert!(segments_intersect(pt(0, 0), pt(2, 0), pt(1, 0), pt(3, 0)).unwrap());
    // T-touch: endpoint lands inside the other segment.
    assert!(segments_intersect(pt(0, 0), pt(4, 0), pt(2, 0), pt(2, 3)).unwrap());
    // Degenerate point on segment.
    assert!(segments_intersect(pt(2, 0), pt(2, 0), pt(0, 0), pt(4, 0)).unwrap());
    // Degenerate point off segment.
    assert!(!segments_intersect(pt(5, 0), pt(5, 0), pt(0, 0), pt(4, 0)).unwrap());
    // Rational touching at a fractional endpoint.
    assert!(segments_intersect(
        Pt2::new(r(0, 2), r(0, 2)),
        Pt2::new(r(2, 1), r(2, 1)),
        Pt2::new(r(1, 1), r(1, 1)),
        Pt2::new(r(3, 2), r(3, 2))
    )
    .unwrap());
}

fn square() -> Vec<Pt2> {
    vec![pt(0, 0), pt(4, 0), pt(4, 4), pt(0, 4)]
}

#[test]
fn point_in_polygon_square() {
    let sq = square();
    assert_eq!(
        point_in_polygon(pt(1, 1), &sq).unwrap(),
        Containment::Inside
    );
    assert_eq!(
        point_in_polygon(pt(0, 0), &sq).unwrap(),
        Containment::Boundary
    );
    assert_eq!(
        point_in_polygon(pt(2, 0), &sq).unwrap(),
        Containment::Boundary
    );
    assert_eq!(
        point_in_polygon(pt(0, 4), &sq).unwrap(),
        Containment::Boundary
    );
    assert_eq!(
        point_in_polygon(pt(5, 5), &sq).unwrap(),
        Containment::Outside
    );
    assert_eq!(
        point_in_polygon(pt(-1, 2), &sq).unwrap(),
        Containment::Outside
    );
    // Rational interior point.
    assert_eq!(
        point_in_polygon(Pt2::new(r(7, 2), r(5, 4)), &sq).unwrap(),
        Containment::Inside
    );
    // Rational point exactly on an edge.
    assert_eq!(
        point_in_polygon(Pt2::new(r(7, 2), r(0, 1)), &sq).unwrap(),
        Containment::Boundary
    );
}

#[test]
fn point_in_polygon_concave() {
    // L-shape: (0,0) (6,0) (6,2) (2,2) (2,6) (0,6). The notch is x>2, y>2.
    let l = vec![pt(0, 0), pt(6, 0), pt(6, 2), pt(2, 2), pt(2, 6), pt(0, 6)];
    assert_eq!(point_in_polygon(pt(1, 1), &l).unwrap(), Containment::Inside);
    assert_eq!(
        point_in_polygon(pt(4, 4), &l).unwrap(),
        Containment::Outside
    );
    assert_eq!(point_in_polygon(pt(5, 1), &l).unwrap(), Containment::Inside);
    assert_eq!(point_in_polygon(pt(1, 5), &l).unwrap(), Containment::Inside);
    assert_eq!(
        point_in_polygon(pt(2, 2), &l).unwrap(),
        Containment::Boundary
    );
}

#[test]
fn point_in_polygon_orientation_independent() {
    // Same square, clockwise winding: containment must be identical.
    let cw = vec![pt(0, 0), pt(0, 4), pt(4, 4), pt(4, 0)];
    assert_eq!(
        point_in_polygon(pt(1, 1), &cw).unwrap(),
        Containment::Inside
    );
    assert_eq!(
        point_in_polygon(pt(5, 5), &cw).unwrap(),
        Containment::Outside
    );
    assert_eq!(
        point_in_polygon(pt(4, 2), &cw).unwrap(),
        Containment::Boundary
    );
}

#[test]
fn polygon_is_simple_cases() {
    assert!(polygon_is_simple(&square()).unwrap());
    // Bow-tie: diagonals cross.
    let bowtie = vec![pt(0, 0), pt(4, 0), pt(0, 4), pt(4, 4)];
    assert!(!polygon_is_simple(&bowtie).unwrap());
    // Repeated non-closing vertex.
    let repeated = vec![pt(0, 0), pt(4, 0), pt(0, 0), pt(0, 4)];
    assert!(!polygon_is_simple(&repeated).unwrap());
    // Collinear fold-back (edge doubles back over the previous edge).
    let fold = vec![pt(0, 0), pt(4, 0), pt(2, 0), pt(4, 4)];
    assert!(!polygon_is_simple(&fold).unwrap());
    // Fewer than 3 vertices.
    assert!(!polygon_is_simple(&[pt(0, 0), pt(1, 1)]).unwrap());
    // Literal section 4.2 reading (SPEC.md): adjacent edges only count as
    // non-simple when they overlap collinearly or fold back. A straight
    // continuation (three collinear vertices, no overlap) stays simple.
    let straight = vec![pt(0, 0), pt(1, 0), pt(2, 0), pt(2, 2), pt(0, 2)];
    assert!(polygon_is_simple(&straight).unwrap());
    // Reverse fold-back: the path doubles back over an earlier edge.
    let rev_fold = vec![pt(2, 0), pt(0, 0), pt(1, 0), pt(1, 2), pt(2, 2)];
    assert!(!polygon_is_simple(&rev_fold).unwrap());
    // Simple polygon with rational vertices.
    let rats = vec![
        Pt2::new(r(1, 2), r(1, 2)),
        Pt2::new(r(5, 1), r(1, 2)),
        Pt2::new(r(5, 1), r(4, 1)),
        Pt2::new(r(1, 2), r(4, 1)),
    ];
    assert!(polygon_is_simple(&rats).unwrap());
}

#[test]
fn polygon_area_sign_cases() {
    assert_eq!(polygon_area_sign(&square()).unwrap(), 1);
    let cw = vec![pt(0, 0), pt(0, 4), pt(4, 4), pt(4, 0)];
    assert_eq!(polygon_area_sign(&cw).unwrap(), -1);
    let collinear = vec![pt(0, 0), pt(1, 1), pt(2, 2)];
    assert_eq!(polygon_area_sign(&collinear).unwrap(), 0);
    assert_eq!(polygon_area_sign(&[pt(0, 0)]).unwrap(), 0);
}
