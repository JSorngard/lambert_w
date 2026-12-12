// Copyright 2026 Johanna Sörngård
// SPDX-License-Identifier: MIT OR Apache-2.0

//! This module contains the implementation of W_0(e^z), the principal branch of e^z.
//! The accuracy is generally within one ulp, except for inputs between -744 and 709 where it is 7 ulps.

use crate::{
    generic_math::{exp, ln, polynomial, powi},
    lambert_w0,
};

/// Computes W_0(e^z) without undue overflow.
///
/// This function is useful for large z where e^z would overflow but W_0(e^z) is still perfectly representable.
///
/// For values between around -744 and 709 this function calls [`lambert_w0`] with an argument of `exp(z)`,
/// for smaller values it returns 0,
/// and for larger values it uses the asymptotic form of the W-function (the smaller `z` is the more terms are used).
/// This results in at most a single call to the logarithm function.
///
/// # Example
///
/// Basic usage:
///
/// ```
/// use lambert_w::lambert_w0_exp;
/// use approx::assert_ulps_eq;
///
/// let z = 1000.0;
/// let w = lambert_w0_exp(z);
///
/// assert_eq!(w, 993.09916947238910);
/// ```
pub fn lambert_w0_exp(z: f64) -> f64 {
    // log(f64::MAX), the largest z for which e^z fits in a 64-bit float.
    const MAX_Z: f64 = 709.782712893384;
    // log(f64::next_up(0).ln()), the smallest z for which e^z is not 0.
    const MIN_Z: f64 = -744.4400719213812;

    if z < MIN_Z {
        0.0
    } else if z <= MAX_Z {
        lambert_w0(exp(z))
    } else if z <= 5.764607523034236e+17 {
        // The critical values in these if statements were determined by the python script `w0exp_critical_values.py` in the `scripts` folder in this crate.
        let lnz = ln(z);
        let mut w = z - lnz;
        if z <= 633997574.076739 {
            w += lnz / z;
            if z <= 1054315.5468651417 {
                w += lnz * polynomial(lnz, [-2.0, 1.0]) / (2.0 * powi(z, 2));
                if z <= 52668.85272253612 {
                    w += lnz * polynomial(lnz, [6.0, -9.0, 2.0]) / (6.0 * powi(z, 3));
                    if z <= 5057.669176436761 {
                        w += lnz * polynomial(lnz, [-24.0, 72.0, -44.0, 6.0]) / (24.0 * powi(z, 4));
                        if z <= 1043.9678776864557 {
                            w += lnz * polynomial(lnz, [120.0, -600.0, 700.0, -250.0, 24.0])
                                / (120.0 * powi(z, 5))
                            // We don't need more terms since this is accurate down to z = 701.7347234759801, which is less than MAX_Z.
                        }
                    }
                }
            }
        }
        w
    } else {
        // z is so large that we can just return z, since W_0(e^z) ~ z for large z.
        // z can also be NaN, but in that case we want to return NaN, which this branch does in that situation.
        z
    }
}
