// Copyright 2024-2026 Johanna Sörngård
// SPDX-License-Identifier: MIT OR Apache-2.0

//! This module contains an implementation of the approximation of the secondary
//! branch of the Lambert W function
//! with 24 bits of accuracy from Fukushima's paper.
//! It is implemented here on 32-bit floats, which most likely reduces the accuracy in some cases.

use crate::generic_math::{ln, rational_function, sqrt};
use crate::{NEG_INV_E_CORRECTION_32_BIT, SMALLEST_F32_IN_DOMAIN};

const INV_SQRT_E: f32 = super::INV_SQRT_E as f32;
const NEG_INV_E: f32 = super::NEG_INV_E as f32;

/// The secondary branch of the [Lambert W function](https://en.wikipedia.org/wiki/Lambert_W_function), computed on 32-bit floats with Fukushima's method[^1].
///
/// Close to the branch point the value of z + 1/e is corrected by adding back the distance between the floating point representation and the true value of -1/e to reduce cancellation error, as done in FLINT[^2].
///
/// Uses the same approximation as [`sp_lambert_wm1`](crate::sp_lambert_wm1), but computes it with 32-bit floats,
/// which results in reduced accuracy.
/// The function has around 20-23 bits of precision, but degrades as the input approaches the branch point.
/// Results with 15 bits of precision have been observed very close to the branch point.
///
/// # Examples
///
/// #### Basic usage
///
/// ```
/// use lambert_w::lambert_wm1f;
/// use approx::assert_ulps_eq;
///
/// let mln4 = lambert_wm1f(-f32::ln(2.0) / 2.0);
///
/// assert_ulps_eq!(mln4, -f32::ln(4.0), epsilon = 0.0, max_ulps = 1);
/// ```
///
/// #### Edge cases
///
/// The smallest (most negative) value for which this function returns a valid float is [`SMALLEST_F32_IN_DOMAIN`],
/// the constant `NEG_INV_E as f32`, which is the next float down, gives [`NAN`](f32::NAN):
///
/// ```
/// use lambert_w::{lambert_wm1f, NEG_INV_E, SMALLEST_F32_IN_DOMAIN};
///
/// assert!(lambert_wm1f(NEG_INV_E as f32).is_nan());
/// assert!(!lambert_wm1f(SMALLEST_F32_IN_DOMAIN).is_nan());
/// ```
///
/// For inputs of 0 the function returns [`NEG_INFINITY`](f32::NEG_INFINITY):
///
/// ```
/// use lambert_w::lambert_wm1f;
///
/// assert_eq!(lambert_wm1f(0.0), f32::NEG_INFINITY);
/// ```
///
/// Inputs larger than 0, as well as inputs of [`NAN`](f32::NAN), result in [`NAN`](f32::NAN):
///
/// ```
/// use lambert_w::{lambert_wm1f, NEG_INV_E};
///
/// assert!(lambert_wm1f(f32::MIN_POSITIVE).is_nan());
/// assert!(lambert_wm1f(f32::NAN).is_nan());
///```
///
/// ## Reference
///
/// [^1]: Toshio Fukushima. **Precise and fast computation of Lambert W function by piecewise minimax rational function approximation with variable transformation**.
/// DOI: [10.13140/RG.2.2.30264.37128](https://doi.org/10.13140/RG.2.2.30264.37128). November 2020.
///
/// [^2]: The FLINT team, ["d_lambertw (double_extras.h)"](https://flintlib.org/doc/double_extras/d_lambertw.html), FLINT: Fast Library for Number Theory, documentation, version 3.7.0-dev, 2026 (generated 2026-10-20, url visited 2026-11-01).
#[must_use = "this is a pure function that only returns a value and has no side effects"]
pub fn lambert_wm1f(z: f32) -> f32 {
    // The critical arguments and coefficients are the same as in the `swm1` module,
    // but their precision has been truncated to fit in 32-bit floats.

    if z < SMALLEST_F32_IN_DOMAIN {
        f32::NAN
    } else if z <= -0.005_480_013 {
        if z <= -0.071_507_71 {
            if z <= -0.207_293_78 {
                // W >= -2.483, Y_-1

                rational_function(
                    -z / (INV_SQRT_E + sqrt((z - NEG_INV_E) + NEG_INV_E_CORRECTION_32_BIT)),
                    [-6.383_723, -74.968_65, -19.714_82, 70.677_33],
                    [1.0, 24.295_837, 64.112_46, 17.994_497],
                )
            } else {
                // W >= -4.032, Y_-2

                rational_function(
                    -z / (INV_SQRT_E + sqrt(z - NEG_INV_E)),
                    [-7.723_328_6, -352.484_68, -1_242.008_9, 1_171.647_6],
                    [1.0, 77.681_244, 648.564_33, 566.701_54],
                )
            }
        } else {
            if z <= -0.020_704_413 {
                // W >= -5.600, Y_-3

                rational_function(
                    -z / (INV_SQRT_E + sqrt(z - NEG_INV_E)),
                    [-9.137_773_5, -1_644.724_5, -28_105.096, 3_896.079_8],
                    [1.0, 272.375_27, 7_929.224, 23_980.123],
                )
            } else {
                // W >= -7.178, Y_-4

                rational_function(
                    -z / (INV_SQRT_E + sqrt(z - NEG_INV_E)),
                    [-10.603_388, -7_733.348_6, -575_482.44, -2.154_552_5e6],
                    [1.0, 1_021.793_9, 111_300.23, 1.261_425_6e6],
                )
            }
        }
    } else {
        if z <= -0.000_074_906_61 {
            if z <= -0.001_367_467 {
                // W >= -8.766, Y_-5

                rational_function(
                    -z / (INV_SQRT_E + sqrt(z - NEG_INV_E)),
                    [-12.108_699, -36_896.535, -1.183_112_7e7, -2.756_583e8],
                    [1.0, 4_044.975_3, 1.741_827_8e6, 7.843_690_4e7],
                )
            } else if z <= -0.000_326_142_27 {
                // W >= -10.367, Y_-6

                rational_function(
                    -z / (INV_SQRT_E + sqrt(z - NEG_INV_E)),
                    [-13.646_762, -179_086.11, -2.508_463_5e8, -2.934_37e10],
                    [1.0, 16_743.826, 2.980_965e7, 5.573_951_5e9],
                )
            } else {
                // W >= -11.983, Y_-7

                rational_function(
                    -z / (INV_SQRT_E + sqrt(z - NEG_INV_E)),
                    [-15.212_958, -884_954.7, -5.529_815_6e9, -3.093_418_7e12],
                    [1.0, 72_009.26, 5.505_901e8, 4.432_489_3e11],
                )
            }
        } else {
            if z <= -1.096_244_5e-19 {
                // W >= -47.518, V_-8

                rational_function(
                    ln(-z),
                    [-0.032_401_163, 2.028_194_2, -0.527_524_3, 0.017_340_295],
                    [1.0, -0.450_042_75, 0.017_154_707, -5.243_819_6e-7],
                )
            } else if z < 0.0 {
                // W >= -317.993, V_-9

                rational_function(
                    ln(-z),
                    [-1.441_124_7, 1.281_927, -0.074_979_36, 0.000_476_363_1],
                    [1.0, -0.072_000_876, 0.000_475_489_33, -4.171_498e-10],
                )
            } else if z == 0.0 {
                f32::NEG_INFINITY
            } else {
                f32::NAN
            }
        }
    }
}
