//! This module implements high-precision versions of the Lambert W and Wright omega functions with arbitrary precision floats from [`dashu`] through a fourth order Householder iterations.

use dashu::{
    float::{round::mode::HalfEven, FBig},
    ibig,
    integer::IBig,
};
use lambert_w::{lambert_w0, lambert_wm1, wright_omega};

const DPS: usize = 80;
const BIG_TWO: IBig = ibig!(2);
const BIG_THREE: IBig = ibig!(3);
const BIG_FIVE: IBig = ibig!(5);

type Float = FBig<HalfEven, 2>;

fn f64_to_big_float(x: f64) -> Float {
    Float::try_from(x).unwrap().with_precision(DPS).value()
}

/// Returns the value of the principal branch of the Lambert W function exactly by using arbitrary precision floats in a fourth order Householder iteration.
pub(crate) fn lambert_w0_reference(z: f64) -> f64 {
    if z == 0.0 {
        return 0.0;
    }

    let w = lambert_w0(z);

    if !w.is_finite() {
        return w;
    }

    let wq: Float = f64_to_big_float(w);
    let zq: Float = f64_to_big_float(z);

    // One iteration of the fourth order Householder method applied to f(w) = ln(w/z) + w.
    // f'(w) = (w + 1)/w, f''(w) = -1/w^2, f'''(w)=2/w^3.
    let rq: Float = (&wq / &zq).ln() + &wq;
    let wqp1: Float = &wq + 1;
    let term1: Float = (&wq * &rq) / &wqp1;
    let term2: Float = -&wq * (&rq).powi(BIG_TWO) / (2 * wqp1.powi(BIG_THREE));
    let term3: Float = (&wq * (1 - 2 * &wq)) * rq.powi(BIG_THREE) / (6 * wqp1.powi(BIG_FIVE));
    let result: Float = wq + term1 + term2 + term3;
    result.to_f64().value()
}

/// Returns the value of the secondary branch of the Lambert W function exactly by using arbitrary precision floats in a fourth order Householder iteration.
pub(crate) fn lambert_wm1_reference(z: f64) -> f64 {
    let w = lambert_wm1(z);

    if !w.is_finite() {
        return w;
    }

    let wq: Float = f64_to_big_float(w);
    let zq: Float = f64_to_big_float(z);

    // One iteration of the fourth order Householder method applied to f(w) = ln(w/z) + w.
    // f'(w) = (w + 1)/w, f''(w) = -1/w^2, f'''(w)=2/w^3.
    let rq: Float = (&wq / &zq).ln() + &wq;
    let wqp1: Float = &wq + 1;
    let term1: Float = (&wq * &rq) / &wqp1;
    let term2: Float = -&wq * (&rq).powi(BIG_TWO) / (2 * wqp1.powi(BIG_THREE));
    let term3: Float = (&wq * (1 - 2 * &wq)) * rq.powi(BIG_THREE) / (6 * wqp1.powi(BIG_FIVE));
    let result: Float = wq + term1 + term2 + term3;
    result.to_f64().value()
}

/// Returns the value of the Wright omega function exactly by using arbitrary precision floats in a fourth order Householder iteration.
pub(crate) fn wright_omega_reference(z: f64) -> f64 {
    let o = wright_omega(z);

    if !o.is_finite() {
        return o;
    }

    let o = if o == 0.0 { z.exp() } else { o };
    if o == 0.0 {
        return o;
    }
    let wq: Float = f64_to_big_float(o);
    let zq: Float = f64_to_big_float(z);

    // One iteration of the fourth order Householder method applied to f(w) = ln(w) - z + w.
    // f'(w) = (w + 1)/w, f''(w) = -1/w^2, f'''(w)=2/w^3.
    let rq: Float = (&wq).ln() + &wq - &zq;
    let wqp1: Float = &wq + 1;
    let term1: Float = (&wq * &rq) / &wqp1;
    let term2: Float = -&wq * (&rq).powi(BIG_TWO) / (2 * wqp1.powi(BIG_THREE));
    let term3: Float = (&wq * (1 - 2 * &wq)) * rq.powi(BIG_THREE) / (6 * wqp1.powi(BIG_FIVE));
    let result: Float = wq + term1 + term2 + term3;
    result.to_f64().value()
}
