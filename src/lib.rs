#![forbid(unsafe_code)]
#![deny(clippy::float_arithmetic)]
#![deny(missing_docs)]

//! `camel-exact`: checked exact rational arithmetic and 2D geometric predicates.
//!
//! The crate uses the Rust standard library (`std`) and has no dependencies of any
//! kind. Every arithmetic operation is checked; overflow is reported as
//! [`ExactError::Overflow`] rather than wrapping or saturating. No floating-point
//! type is used anywhere in this crate.

pub mod geom;
pub mod rat;

pub use geom::{
    orient, point_in_polygon, point_on_segment, polygon_area_sign, polygon_is_simple,
    segments_intersect, Containment, Pt2,
};
pub use rat::{ExactError, Rat};
