#![allow(clippy::excessive_precision)]

use crate::generic_math::{exp, ln, rational_function};

/// The [Wright ω function](https://en.wikipedia.org/wiki/Wright_Omega_Function), the inverse of ln(x) + x, computed to 24 bits of accuracy on 64-bit floats with Fukushima's method [^1].
///
/// Related to the Lambert W function as ω(x) = W<sub>0</sub>(e<sup>x</sup>).
///
/// ## Examples
///
/// #### Basic usage
///
/// ```
/// use lambert_w::sp_wright_omega;
/// use approx::assert_relative_eq;
///
/// let z = 1000.0;
/// let ω = sp_wright_omega(z);
///
/// assert_relative_eq!(ω, 993.09916947238910, max_relative = f64::from(f32::EPSILON));
/// ```
///
/// #### Edge cases
///
/// An input of negative infinity gives zero, and positive infinity gives positive infinity:
///
/// ```
/// use lambert_w::sp_wright_omega;
///
/// assert_eq!(sp_wright_omega(f64::NEG_INFINITY), 0.0);
/// assert_eq!(sp_wright_omega(f64::INFINITY), f64::INFINITY);
/// ```
///
/// An input of [`NAN`](f64::NAN) gives `NAN`:
///
/// ```
/// use lambert_w::sp_wright_omega;
///
/// assert!(sp_wright_omega(f64::NAN).is_nan());
/// ```
///
/// ## Reference
///
/// [^1]: Toshio Fukushima, **Fast computation of Wright ω function by piecewise minimax rational function approximation**, DOI: [10.13140/RG.2.2.27086.28481](https://doi.org/10.13140/RG.2.2.27086.28481), October 2020,
#[must_use = "this is a pure function that only returns a value and has no side effects"]
pub fn sp_wright_omega(x: f64) -> f64 {
    // The critical arguments in the if-statements are from table 1 in the paper.
    // The coefficients in the rational functions are from tables 3 to 10 in the paper.

    if x < 0.0 {
        if x < -747.0 {
            0.0
        } else if x > -1.5361328125 {
            rational_function(
                x,
                [
                    0.56714332412913594105,
                    0.30630103389199964412,
                    0.065488479920380545308,
                    0.0055153146890067064962,
                ],
                [
                    1.0,
                    -0.098030204674124009540,
                    0.048080407489229590984,
                    -0.0059765940139383360353,
                ],
            )
        } else {
            let z = exp(x);
            z * rational_function(
                z,
                [
                    0.99999994780930851871,
                    1.7117216658039714225,
                    0.20020967452709029641,
                ],
                [1.0, 2.7117066932638613716, 1.4126040690619524729],
            )
        }
    } else {
        if x < 185.2001953125 {
            if x < 7.6552734375 {
                if x < 2.203125 {
                    rational_function(
                        x,
                        [
                            0.56714325667175331149,
                            0.44204947590429385038,
                            0.14123153221018897281,
                            0.019283157443287762404,
                        ],
                        [
                            1.0,
                            0.14132449647937415562,
                            0.028964643040169025625,
                            -0.00058168896756415762409,
                        ],
                    )
                } else {
                    rational_function(
                        x,
                        [
                            0.55937806741718427872,
                            0.67956527580178828073,
                            0.29360195457159048827,
                            0.077448100646826501154,
                        ],
                        [
                            1.0,
                            0.52881376120351465894,
                            0.081772927185747068186,
                            -0.000068175768290343786070,
                        ],
                    )
                }
            } else {
                if x < 30.7646484375 {
                    rational_function(
                        x,
                        [
                            0.66104047907992020205,
                            0.37877035567803743984,
                            0.19919433126748008768,
                        ],
                        [
                            1.0,
                            0.20879650605789737260,
                            -0.00016947736903018769532,
                            2.2611377444850837652e-6,
                            -1.4348602911552556686e-8,
                        ],
                    )
                } else {
                    rational_function(
                        x,
                        [
                            -0.055532700852464479829,
                            0.58620887075870905428,
                            0.11673091868753091923,
                            0.0013099637156785891028,
                        ],
                        [
                            1.0,
                            0.12434745866188878179,
                            0.0013137744766148976193,
                            -2.9307591501706925573e-9,
                        ],
                    )
                }
            }
        } else {
            if x < 139137.1328125 {
                if x < 2190.048828125 {
                    rational_function(
                        x,
                        [
                            -2.4215867305897768568,
                            0.91134105496756911035,
                            0.016155964675360530461,
                            0.000021533578597524674756,
                        ],
                        [
                            1.0,
                            0.016326356740840015012,
                            0.000021540941180994856067,
                            -6.2370181632692660205e-13,
                        ],
                    )
                } else {
                    rational_function(
                        x,
                        [
                            -5.4363612354490970051,
                            0.99287748389227933136,
                            0.00084052457998910664879,
                            4.8894415007562386657e-8,
                        ],
                        [
                            1.0,
                            0.00084106912846565636966,
                            4.8895005847922485747e-8,
                            -1.4160730956370852941e-18,
                        ],
                    )
                }
            } else {
                if x < 5.764607523034236e+17 {
                    // The value in this if branch was obtained with a binary seach with `mpmath` in python.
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
