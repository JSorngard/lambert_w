//! This module tests the functions in the crate on high precision references implemented on arbitrary precision floats in `dashu`.

mod common;

use approx::assert_ulps_eq;
use common::W_MAX_ULPS;
use dashu::{
    float::{round::mode::HalfEven, FBig},
    integer::IBig,
};
use lambert_w::{lambert_w0, lambert_wm1, wright_omega, SMALLEST_F64_IN_DOMAIN};
use rand::{
    distr::{Distribution, Uniform},
    rngs::SmallRng,
    RngExt, SeedableRng,
};
use rayon::iter::{IntoParallelIterator, ParallelIterator};

use std::{panic, process};

const DPS: usize = 80;
const SEED: u64 = 42;
const RANDOM_TEST_SIZE: usize = 200_000;

type Float = FBig<HalfEven, 2>;

fn f64_to_big_float(x: f64) -> Float {
    Float::try_from(x).unwrap().with_precision(DPS).value()
}

/// Returns the value of the principal branch of the Lambert W function exactly by using arbitrary precision floats in a fourth order Householder iteration.
fn lambert_w0_reference(z: f64) -> f64 {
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
    let term2: Float = -&wq * &rq * &rq / (2 * wqp1.powi(IBig::from(3)));
    let term3: Float =
        (&wq * (1 - 2 * &wq)) * rq.powi(IBig::from(3)) / (6 * wqp1.powi(IBig::from(5)));
    let result: Float = wq + term1 + term2 + term3;
    result.to_f64().value()
}

/// Returns the value of the secondary branch of the Lambert W function exactly by using arbitrary precision floats in a fourth order Householder iteration.
fn lambert_wm1_reference(z: f64) -> f64 {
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
    let term2: Float = -&wq * &rq * &rq / (2 * wqp1.powi(IBig::from(3)));
    let term3: Float =
        (&wq * (1 - 2 * &wq)) * rq.powi(IBig::from(3)) / (6 * wqp1.powi(IBig::from(5)));
    let result: Float = wq + term1 + term2 + term3;
    result.to_f64().value()
}

/// Returns the value of the Wright omega function exactly by using arbitrary precision floats in a fourth order Householder iteration.
fn wright_omega_reference(z: f64) -> f64 {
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
    let term2: Float = -&wq * &rq * &rq / (2 * wqp1.powi(IBig::from(3)));
    let term3: Float =
        (&wq * (1 - 2 * &wq)) * rq.powi(IBig::from(3)) / (6 * wqp1.powi(IBig::from(5)));
    let result: Float = wq + term1 + term2 + term3;
    result.to_f64().value()
}

#[test]
fn compare_with_references_across_whole_axis() {
    let min_ord = f64::next_up(0.0).log10().floor() as i32;
    let max_ord = f64::MAX.log10().floor() as i32;

    let orig_hook = panic::take_hook();
    panic::set_hook(Box::new(move |panic_info| {
        // invoke the default handler and exit the process
        orig_hook(panic_info);
        process::exit(1);
    }));

    ((min_ord + 1)..=max_ord).into_par_iter().for_each(|j| {
        //((min_ord + 1)..=max_ord).for_each(|j| {
        let min_z = f64::powf(10.0, f64::from(j - 1));
        let max_z = f64::powf(10.0, f64::from(j));

        println!("Testing range {min_z:?} to {max_z:?} across whole axis");
        for z in Uniform::new_inclusive(min_z, max_z)
            .unwrap()
            .sample_iter(SmallRng::seed_from_u64(SEED))
            .take(RANDOM_TEST_SIZE)
        {
            let actual = lambert_w0(z);
            let expected = lambert_w0_reference(z);

            assert_ulps_eq!(actual, expected, epsilon = 0.0, max_ulps = W_MAX_ULPS + 1);

            let actual = wright_omega(z);
            let expected = wright_omega_reference(z);
            assert_ulps_eq!(actual, expected, epsilon = 0.0, max_ulps = W_MAX_ULPS + 1);

            let actual = wright_omega(-z);
            let expected = wright_omega_reference(-z);
            assert_ulps_eq!(actual, expected, epsilon = 0.0, max_ulps = W_MAX_ULPS + 1);
        }
    });
}

#[test]
fn compare_with_references_between_neg_inv_e_and_zero() {
    let min_ord = f64::next_up(0.0).log10().floor() as i32;
    let max_ord = -1;

    let orig_hook = panic::take_hook();
    panic::set_hook(Box::new(move |panic_info| {
        // invoke the default handler and exit the process
        orig_hook(panic_info);
        process::exit(1);
    }));

    ((min_ord + 1)..=max_ord).into_par_iter().for_each(|j| {
        //((min_ord + 1)..=max_ord).for_each(|j| {
        let min_z = f64::powf(10.0, f64::from(j - 1));
        let max_z = f64::powf(10.0, f64::from(j));

        println!(
            "Testing range {:?} to {:?} between -1/e and 0",
            -max_z, -min_z
        );
        for z in Uniform::new_inclusive(min_z, max_z)
            .unwrap()
            .sample_iter(SmallRng::seed_from_u64(SEED))
            .take(RANDOM_TEST_SIZE)
        {
            let z = -z;

            let actual = lambert_w0(z);
            let expected = lambert_w0_reference(z);

            assert_ulps_eq!(actual, expected, epsilon = 0.0, max_ulps = W_MAX_ULPS + 1);

            let actual = lambert_wm1(z);
            let expected = lambert_wm1_reference(z);

            assert_ulps_eq!(actual, expected, epsilon = 0.0, max_ulps = W_MAX_ULPS + 1);
        }
    });

    let mut rng = SmallRng::seed_from_u64(SEED);
    for _ in 0..RANDOM_TEST_SIZE {
        let z = rng.random_range(SMALLEST_F64_IN_DOMAIN..=-0.1);

        let actual = lambert_w0(z);
        let expected = lambert_w0_reference(z);

        assert_ulps_eq!(actual, expected, epsilon = 0.0, max_ulps = W_MAX_ULPS + 1);

        let actual = lambert_wm1(z);
        let expected = lambert_wm1_reference(z);

        assert_ulps_eq!(actual, expected, epsilon = 0.0, max_ulps = W_MAX_ULPS + 1);
    }
}
