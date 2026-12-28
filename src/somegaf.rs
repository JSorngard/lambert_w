use crate::generic_math::{exp, ln, rational_function};

/// The [Wright ω function](https://en.wikipedia.org/wiki/Wright_Omega_Function), the inverse of ln(x) + x, computed on 32-bit floats with Fukushima's method [^1].
///
/// Related to the Lambert W function as ω(x) = W<sub>0</sub>(e<sup>x</sup>).
///
/// Uses the same approximation as [`sp_wright_omega`](crate::sp_wright_omega), but computes it with 32-bit floats,
/// which may result in reduced accuracy. Exhaustive tests have shown a maximum error of 5 ULPs.
///
/// ## Examples
///
/// #### Basic usage
///
/// ```
/// use lambert_w::wright_omegaf;
/// use approx::assert_ulps_eq;
///
/// let z = 1000.0;
/// let ω = wright_omegaf(z);
///
/// assert_ulps_eq!(ω, 993.0992, epsilon = 0.0, max_ulps = 2);
/// ```
///
/// #### Edge cases
///
/// An input of negative infinity gives zero, and positive infinity gives positive infinity:
///
/// ```
/// use lambert_w::wright_omegaf;
///
/// assert_eq!(wright_omegaf(f32::NEG_INFINITY), 0.0);
/// assert_eq!(wright_omegaf(f32::INFINITY), f32::INFINITY);
/// ```
///
/// An input of [`NAN`](f32::NAN) gives `NAN`:
///
/// ```
/// use lambert_w::wright_omegaf;
///
/// assert!(wright_omegaf(f32::NAN).is_nan());
/// ```
///
/// ## Reference
///
/// [^1]: Toshio Fukushima, **Fast computation of Wright ω function by piecewise minimax rational function approximation**, DOI: [10.13140/RG.2.2.27086.28481](https://doi.org/10.13140/RG.2.2.27086.28481), October 2020,
#[must_use = "this is a pure function that only returns a value and has no side effects"]
pub fn wright_omegaf(x: f32) -> f32 {
    // The critical arguments and coefficients are the same as for `sp_wright_omega`, but shortened to 32-bit floats.

    if x < 0.0 {
        if x < -747.0 {
            0.0
        } else if x > -1.536_132_8 {
            rational_function(
                x,
                [0.567_143_3, 0.306_301_03, 0.065_488_48, 0.005_515_314_6],
                [1.0, -0.098_030_2, 0.048_080_407, -0.005_976_594],
            )
        } else {
            let z = exp(x);
            z * rational_function(
                z,
                [0.999_999_94, 1.711_721_7, 0.200_209_68],
                [1.0, 2.711_706_6, 1.412_604_1],
            )
        }
    } else {
        if x < 185.200_2 {
            if x < 7.655_273_4 {
                if x < 2.203125 {
                    rational_function(
                        x,
                        [0.567_143_26, 0.442_049_47, 0.141_231_54, 0.019_283_157],
                        [1.0, 0.141_324_49, 0.028_964_642, -0.000_581_688_95],
                    )
                } else {
                    rational_function(
                        x,
                        [0.559_378_1, 0.679_565_25, 0.293_601_96, 0.077_448_1],
                        [1.0, 0.528_813_8, 0.081_772_92, -0.000_068_175_77],
                    )
                }
            } else {
                if x < 30.764_648 {
                    rational_function(
                        x,
                        [0.661_040_5, 0.378_770_35, 0.199_194_33],
                        [
                            1.0,
                            0.208_796_5,
                            -0.000_169_477_37,
                            2.261_137_8e-6,
                            -1.434_860_3e-8,
                        ],
                    )
                } else {
                    rational_function(
                        x,
                        [-0.055_532_7, 0.586_208_9, 0.116_730_92, 0.001_309_963_8],
                        [1.0, 0.124_347_456, 0.001_313_774_5, -2.930_759_2e-9],
                    )
                }
            }
        } else {
            if x < 139_137.13 {
                if x < 2_190.048_8 {
                    rational_function(
                        x,
                        [-2.421_586_8, 0.911_341_1, 0.016_155_964, 0.000_021_533_579],
                        [1.0, 0.016_326_357, 0.000_021_540_942, -6.237_018_3e-13],
                    )
                } else {
                    rational_function(
                        x,
                        [-5.436_361_3, 0.992_877_5, 0.000_840_524_56, 4.889_441_4e-8],
                        [1.0, 0.000_841_069_15, 4.889_500_7e-8, -1.416_073_1e-18],
                    )
                }
            } else {
                if x < 1e18 {
                    // Single Newton correction applied to the asymptotic solution, x
                    x * (1.0 - ln(x) / (x + 1.0))
                } else {
                    // x is so large that the difference between x and ω(x) is less than what can be seen in the floating point representation.
                    // x can also be NAN, but then we want to return NAN, so this branch is correct then too.
                    x
                }
            }
        }
    }
}
