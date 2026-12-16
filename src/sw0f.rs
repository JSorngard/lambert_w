// Copyright 2024-2026 Johanna Sörngård
// SPDX-License-Identifier: MIT OR Apache-2.0

//! This module contains an implementation of the approximation of the principal
//! branch of the Lambert W function
//! with 24 bits of accuracy from Fukushima's paper.
//! It is implemented here on 32-bit floats, which most likely reduces the accuracy in some cases.

use crate::{
    generic_math::{ln, rational_function, sqrt},
    NEG_INV_E_CORRECTION_32_BIT, SMALLEST_F32_IN_DOMAIN,
};

const NEG_INV_E: f32 = crate::NEG_INV_E as f32;
const MIN_TRICKY_Z: f32 = crate::MIN_TRICKY_Z as f32;
const MAX_TRICKY_Z: f32 = crate::MAX_TRICKY_Z as f32;

/// The principal branch of the Lambert W function, computed on 32-bit floats with a method based on Fukushima's[^1].
///
/// The implementation follows the description in Fukushima's paper[^1] except around zero, where the function is implemented in terms of it's Taylor polynomial[^2],
/// and close to the branch point where the value of z + 1/e is corrected by adding back the distance between the floating point representation and the true value of 1/e to reduce cancellation error, as done in FLINT[^3].
///
/// Uses the same approximation as [`sp_lambert_w0`](crate::sp_lambert_w0), but computes it with 32-bit floats,
/// which results in reduced accuracy.
/// The function has around 20-23 bits of precision, but degrades as the input approaches the branch point.
/// Results with 14 bits of precision have been observed very close to the branch point.
///
/// # Examples
///
/// #### Basic usage
///
/// ```
/// use lambert_w::lambert_w0f;
/// use approx::assert_ulps_eq;
///
/// let Ω = lambert_w0f(1.0);
///
/// assert_ulps_eq!(Ω, 0.56714329, epsilon = 0.0, max_ulps = 1);
/// ```
///
/// #### Edge cases
///
/// The smallest (most negative) value for which this function returns a valid float is [`SMALLEST_F32_IN_DOMAIN`],
/// the constant `NEG_INV_E as f32`, which is the next float down, gives [`NAN`](f64::NAN):
///
/// ```
/// use lambert_w::{lambert_w0f, NEG_INV_E, SMALLEST_F32_IN_DOMAIN};
///
/// assert!(lambert_w0f(NEG_INV_E as f32).is_nan());
/// assert!(!lambert_w0f(SMALLEST_F32_IN_DOMAIN).is_nan());
/// ```
///
/// An input of [`INFINITY`](f32::INFINITY) gives [`INFINITY`](f32::INFINITY) and an input of [`NAN`](f32::NAN) results in [`NAN`](f32::NAN):
///
/// ```
/// use lambert_w::lambert_w0f;
///
/// assert_eq!(lambert_w0f(f32::INFINITY), f32::INFINITY);
/// assert!(lambert_w0f(f32::NAN).is_nan());
/// ```
///
/// ## References
///
/// [^1]: Toshio Fukushima. **Precise and fast computation of Lambert W function by piecewise minimax rational function approximation with variable transformation**.
/// DOI: [10.13140/RG.2.2.30264.37128](https://doi.org/10.13140/RG.2.2.30264.37128). November 2020.
///
/// [^2]: Equation (5) in section 4.13 of the Digital Library of Math Functions by NIST, [DLMF 4.13.5](https://dlmf.nist.gov/4.13.E5), release 1.2.8 of 2026-09-15.
///
/// [^3]: The FLINT team, ["d_lambertw (double_extras.h)"](https://flintlib.org/doc/double_extras/d_lambertw.html), FLINT: Fast Library for Number Theory, documentation, version 3.7.0-dev, 2026 (generated 2026-10-20, url visited 2026-11-01).
#[must_use = "this is a pure function that only returns a value and has no side effects"]
pub fn lambert_w0f(z: f32) -> f32 {
    if z < SMALLEST_F32_IN_DOMAIN {
        f32::NAN
    } else {
        // Fukushima's approximation.
        // The critical arguments and coefficients are the same as in the `sw0` module,
        // but their precision has been truncated to fit in 32-bit floats.

        if z <= 4.995_019e9 {
            if z <= 4_705.919 {
                if z <= 30.539_143 {
                    if z <= 2.008_217_8 {
                        if (MIN_TRICKY_Z..MAX_TRICKY_Z).contains(&z) {
                            // In this region Fukushima's approximation suffers from cancellation error
                            // and occationally has an error larger than 7 ULPs.
                            // So here we write W_0(z) = z - z^2*R(z) and approximate R(z) as a minimax rational function in the variable t = z + 1/4.
                            let t = z + 0.25;
                            z - z
                                * z
                                * rational_function(
                                    t,
                                    [
                                        1.718_447_298_864_747_2,
                                        39.551_299_721_144_42,
                                        351.223_084_353_991_9,
                                        1_534.521_516_918_666_5,
                                        3_506.097_381_107_770_6,
                                        4_145.981_711_245_337,
                                        2_377.151_292_645_373,
                                        572.754_626_126_546,
                                        41.165_347_280_612_95,
                                        0.016_660_251_548_012_76,
                                    ],
                                    [
                                        1.0,
                                        26.418_949_968_323_55,
                                        278.621_026_941_368_03,
                                        1_511.969_125_993_633_5,
                                        4_554.288_006_989_426,
                                        7_699.679_719_111_796,
                                        7_088.853_914_723_35,
                                        3_301.365_779_352_649,
                                        671.691_218_354_095_6,
                                        42.299_986_554_926_555,
                                    ],
                                )
                        } else {
                            // W <= 0.854, X_1

                            rational_function(
                                // When we add 1/e we introduce a cancellation error that matters close to the branch point.
                                // We compensate for that here.
                                sqrt((z - NEG_INV_E) + NEG_INV_E_CORRECTION_32_BIT),
                                [
                                    -0.999_999_94,
                                    0.055_730_052,
                                    2.126_973_2,
                                    0.813_511_25,
                                    0.016_324_88,
                                ],
                                [1.0, 2.275_906_6, 1.367_597, 0.186_158_24],
                            )
                        }
                    } else {
                        // W <= 2.502, X_2

                        rational_function(
                            sqrt(z - NEG_INV_E),
                            [-0.985_519_7, 1.077_497_6, 0.871_751, 0.054_352_727],
                            [1.0, 1.186_101_4, 0.249_962_99, 0.006_881_369],
                        )
                    }
                } else {
                    if z <= 371.669_83 {
                        // W <= 4.430, X_3

                        rational_function(
                            sqrt(z - NEG_INV_E),
                            [-0.762_397_1, 1.231_773_1, 0.243_424_48, 0.004_320_601_5],
                            [1.0, 0.579_386_23, 0.046_601_43, 0.000_435_128_17],
                        )
                    } else {
                        // W <= 6.574, X_4

                        rational_function(
                            sqrt(z - NEG_INV_E),
                            [0.085_801_244, 0.825_397_97, 0.039_781_96, 0.000_187_855_8],
                            [1.0, 0.213_380_77, 0.005_462_672, 0.000_015_449_534],
                        )
                    }
                }
            } else {
                if z <= 1.559_333_4e7 {
                    if z <= 64_640.797 {
                        // W <= 8.892, X_5

                        rational_function(
                            sqrt(z - NEG_INV_E),
                            [1.621_924_5, 0.388_691_46, 0.004_575_064_4, 5.538_467e-6],
                            [1.0, 0.065_219_46, 0.000_478_827_6, 3.809_482_8e-7],
                        )
                    } else if z <= 965_649.030_871_163_2 {
                        // W <= 11.351, X_6

                        rational_function(
                            sqrt(z - NEG_INV_E),
                            [3.621_899_6, 0.148_846_46, 0.000_424_696_22, 1.279_018e-7],
                            [1.0, 0.017_985_659, 0.000_035_446_45, 7.506_249e-9],
                        )
                    } else {
                        // W <= 13.928, X_7

                        rational_function(
                            sqrt(z - NEG_INV_E),
                            [5.907_337, 0.050_053_652, 0.000_034_072_15, 2.481_206_6e-9],
                            [1.0, 0.004_655_899, 2.344_944_5e-6, 1.263_143e-10],
                        )
                    }
                } else {
                    if z <= 2.702_564_2e8 {
                        // W <= 16.605, X_8

                        rational_function(
                            sqrt(z - NEG_INV_E),
                            [8.382_601, 0.015_360_346, 2.443_338_4e-6, 4.185_680_3e-11],
                            [1.0, 0.001_150_742_3, 1.422_142_9e-7, 1.873_917_3e-12],
                        )
                    } else {
                        // W <= 19.368, X_9

                        rational_function(
                            sqrt(z - NEG_INV_E),
                            [10.996_675, 0.004_394_213_7, 1.596_666_6e-7, 6.266_538_4e-13],
                            [1.0, 0.000_273_837_56, 8.015_706e-9, 2.495_698_2e-14],
                        )
                    }
                }
            }
        } else {
            if z <= 2.393_255_2e16 {
                if z <= 9.791_115e10 {
                    // W <= 22.207, X_10

                    rational_function(
                        sqrt(z - NEG_INV_E),
                        [13.719_833, 0.001_187_444_4, 9.630_338e-9, 8.443_452e-15],
                        [1.0, 0.000_063_056_37, 4.235_876_6e-10, 3.020_540_4e-16],
                    )
                } else if z <= 2.025_975_4e12 {
                    // W <= 25.114, X_11

                    rational_function(
                        sqrt(z - NEG_INV_E),
                        [16.533_12, 0.000_305_831_26, 5.411_295e-10, 1.034_713e-16],
                        [1.0, 0.000_014_099_161_5, 2.112_109_6e-11, 3.352_692_7e-18],
                    )
                } else if z <= 4.407_744_6e13 {
                    // W <= 28.082, X_12

                    rational_function(
                        sqrt(z - NEG_INV_E),
                        [
                            19.423_52,
                            0.000_075_559_27,
                            2.853_002_4e-11,
                            1.162_962_7e-18,
                        ],
                        [1.0, 3.069_209_2e-6, 9.986_661e-13, 3.437_671_8e-20],
                    )
                } else if z <= 1.004_838_2e15 {
                    // W <= 31.106, X_13

                    rational_function(
                        sqrt(z - NEG_INV_E),
                        [
                            22.381_577,
                            0.000_017_994_724,
                            1.419_487_7e-12,
                            1.207_110_5e-20,
                        ],
                        [1.0, 6.518_396e-7, 4.495_866_6e-14, 3.275_542_8e-22],
                    )
                } else {
                    // W <= 34.182, X_14

                    rational_function(
                        sqrt(z - NEG_INV_E),
                        [25.400_105, 4.146_738e-6, 6.696_27e-14, 1.163_790_5e-22],
                        [1.0, 1.352_980_1e-7, 1.933_608e-15, 2.914_939_7e-24],
                    )
                }
            } else {
                if z <= 4.103_566e20 {
                    if z <= 5.939_799_6e17 {
                        // W <= 37.306, X_15

                        rational_function(
                            sqrt(z - NEG_INV_E),
                            [28.473_455, 9.274_682_5e-7, 3.006_899e-15, 1.047_355_7e-24],
                            [1.0, 2.748_649e-8, 7.967_898_6e-17, 2.433_166_6e-26],
                        )
                    } else if z <= 1.532_693_8e19 {
                        // W <= 40.475, X_16

                        rational_function(
                            sqrt(z - NEG_INV_E),
                            [31.597_055, 2.018_422_5e-7, 1.289_578_8e-16, 8.836_117e-27],
                            [1.0, 5.472_394_5e-9, 3.153_773e-18, 1.912_203_5e-28],
                        )
                    } else {
                        // W <= 43.687, X_17

                        rational_function(
                            sqrt(z - NEG_INV_E),
                            [34.767_124, 4.283_08e-8, 5.297_588_5e-18, 7.014_551_6e-29],
                            [1.0, 1.068_930_2e-9, 1.201_67e-19, 1.419_524_4e-30],
                        )
                    }
                } else {
                    if z < f32::INFINITY {
                        // W <= 319.673, U_18

                        rational_function(
                            ln(z),
                            [-0.607_023_7, 0.698_287_2, 0.075_795_14, 0.000_516_692_6],
                            [1.0, 0.079_048_43, 0.000_517_609_94, -4.243_840_3e-10],
                        )
                    } else {
                        // In the branch the input was either +infinity or NaN,
                        // in both cases the output of the W function happens to match the input.
                        z
                    }
                }
            }
        }
    }
}
