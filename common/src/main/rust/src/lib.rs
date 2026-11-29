//! Platform-independent computation for Unified LIB Kernel.
//!
//! [`geometry`] and [`motion`] can be used independently of the migrated
//! [`star_lifter`] policies. Workspace state and batch buffers belong to the caller.
//!
//! ```
//! use sh_common_lib_ulk::{geometry, motion};
//! use std::f64::consts::FRAC_PI_2;
//!
//! let mut points = [[2.0, FRAC_PI_2], [1.0, 0.0]];
//! geometry::polar_to_cartesian_in_place(&mut points);
//! assert_eq!(points[1], [1.0, 0.0]);
//! let sample = motion::damped_response(0.0, 0.0, 1.0, 5.0, 2.0);
//! assert!((0.0..1.0).contains(&sample.value));
//! ```

#![forbid(unsafe_code)]

pub mod geometry;
pub mod motion;
pub mod star_lifter;
