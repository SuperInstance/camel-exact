#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]
#![deny(clippy::float_arithmetic)]
#![deny(missing_docs)]

//! `camel-exact`: checked exact rational arithmetic and 2D geometric predicates.
//!
//! Default features enable `std`. With default features the crate behaves as the
//! published 0.1.2 host library: `String` / `Vec` canonical forms, and
//! [`ExactError`] implements [`std::error::Error`].
//!
//! `--no-default-features` builds the same kernel as `#![no_std]` without an
//! allocator. Arithmetic, parse, compare, and the 2D predicates stay available.
//! `--features alloc` (without `std`) restores [`Rat::to_canonical_string`] and
//! [`Rat::write_canonical`].
//!
//! The crate has no third-party dependencies. Every arithmetic operation is
//! checked; overflow is reported as [`ExactError::Overflow`] rather than wrapping
//! or saturating. No floating-point type is used anywhere in this crate.
//!
//! ```
//! use camel_exact::{orient, Pt2, Rat};
//!
//! let a = Pt2::new(Rat::from_int(0), Rat::from_int(0));
//! let b = Pt2::new(Rat::from_int(1), Rat::from_int(0));
//! let c = Pt2::new(Rat::from_int(0), Rat::from_int(1));
//! assert_eq!(orient(a, b, c).unwrap(), 1);
//! ```

#[cfg(feature = "alloc")]
extern crate alloc;

pub mod geom;
pub mod rat;

pub use geom::{
    orient, point_in_polygon, point_on_segment, polygon_area_sign, polygon_is_simple,
    segments_intersect, Containment, Pt2,
};
pub use rat::{ExactError, Rat};
