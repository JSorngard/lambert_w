// Copyright 2026 Johanna Sörngård
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::wright_omega;

#[deprecated(since = "2.3.0", note = "use `wright_omega` instead")]
#[doc(hidden)]
/// Computes W<sub>0</sub>(e<sup>z</sup>) without undue overflow.
///
/// This is equal to the Wright omega function, so this function just delegates to [`wright_omega`].
///
/// ## Example
///
/// Basic usage:
///
/// ```
/// # #[allow(deprecated)]
/// use lambert_w::lambert_w0_exp;
/// use approx::assert_ulps_eq;
///
/// let z = 1000.0;
/// let w = lambert_w0_exp(z);
///
/// assert_ulps_eq!(w, 993.09916947238910, epsilon = 0.0, max_ulps = 1);
/// ```
#[inline]
pub fn lambert_w0_exp(z: f64) -> f64 {
    wright_omega(z)
}
