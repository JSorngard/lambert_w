//! This module tests the functions in the crate on high precision references implemented on arbitrary precision floats in `dashu`.

mod common;
mod reference;

use approx::assert_ulps_eq;
use common::W_MAX_ULPS;
use reference::{lambert_w0_reference, lambert_wm1_reference, wright_omega_reference};

use lambert_w::{lambert_w0, lambert_wm1, wright_omega, SMALLEST_F64_IN_DOMAIN};
use rand::{
    distr::{Distribution, Uniform},
    rngs::SmallRng,
    SeedableRng,
};

const SEED: u64 = 42;
// The number of random tests per magnitude.
// Ideally this would be ~200_000,
// but the reference functions are too slow.
const RANDOM_TEST_SIZE: usize = 1_000;

#[test]
fn compare_w0_with_references_across_whole_positive_axis() {
    let min_ord = f64::next_up(0.0).log10().floor() as i32;
    let max_ord = f64::MAX.log10().floor() as i32;

    for j in (min_ord + 1)..=max_ord {
        let min_z = f64::powf(10.0, f64::from(j - 1));
        let max_z = f64::powf(10.0, f64::from(j));

        println!("Testing w0 over range {min_z:?} to {max_z:?} across whole positive axis");
        for z in Uniform::new_inclusive(min_z, max_z)
            .unwrap()
            .sample_iter(SmallRng::seed_from_u64(SEED))
            .take(RANDOM_TEST_SIZE)
        {
            assert_ulps_eq!(
                lambert_w0(z),
                lambert_w0_reference(z),
                epsilon = 0.0,
                max_ulps = W_MAX_ULPS + 1
            );
        }
    }
}

#[test]
fn compare_wright_omega_with_references_across_whole_positive_axis() {
    let min_ord = f64::next_up(0.0).log10().floor() as i32;
    let max_ord = f64::MAX.log10().floor() as i32;

    for j in (min_ord + 1)..=max_ord {
        let min_z = f64::powf(10.0, f64::from(j - 1));
        let max_z = f64::powf(10.0, f64::from(j));

        println!(
            "Testing wright_omega over range {min_z:?} to {max_z:?} across whole positive axis"
        );
        for z in Uniform::new_inclusive(min_z, max_z)
            .unwrap()
            .sample_iter(SmallRng::seed_from_u64(SEED))
            .take(RANDOM_TEST_SIZE)
        {
            assert_ulps_eq!(
                wright_omega(z),
                wright_omega_reference(z),
                epsilon = 0.0,
                max_ulps = W_MAX_ULPS + 1
            );
        }
    }
}

#[test]
fn compare_wright_omega_with_references_across_whole_negative_axis() {
    let min_ord = f64::next_up(0.0).log10().floor() as i32;
    let max_ord = f64::MAX.log10().floor() as i32;

    for j in (min_ord + 1)..=max_ord {
        let min_z = f64::powf(10.0, f64::from(j - 1));
        let max_z = f64::powf(10.0, f64::from(j));

        println!(
            "Testing wright_omega over range {min_z:?} to {max_z:?} across whole negative axis"
        );
        for z in Uniform::new_inclusive(min_z, max_z)
            .unwrap()
            .sample_iter(SmallRng::seed_from_u64(SEED))
            .take(RANDOM_TEST_SIZE)
        {
            assert_ulps_eq!(
                wright_omega(-z),
                wright_omega_reference(-z),
                epsilon = 0.0,
                max_ulps = W_MAX_ULPS + 1
            );
        }
    }
}

#[test]
fn compare_w0_with_references_between_neg_inv_e_and_zero() {
    let min_ord = f64::next_up(0.0).log10().floor() as i32;
    let max_ord = -1;

    for j in (min_ord + 1)..=max_ord {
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
            assert_ulps_eq!(
                lambert_w0(z),
                lambert_w0_reference(z),
                epsilon = 0.0,
                max_ulps = W_MAX_ULPS + 1
            );
        }
    }

    for z in Uniform::new_inclusive(SMALLEST_F64_IN_DOMAIN, -0.1)
        .unwrap()
        .sample_iter(SmallRng::seed_from_u64(SEED))
        .take(RANDOM_TEST_SIZE)
    {
        assert_ulps_eq!(
            lambert_w0(z),
            lambert_w0_reference(z),
            epsilon = 0.0,
            max_ulps = W_MAX_ULPS + 1
        );
    }
}

#[test]
fn compare_wm1_with_references_between_neg_inv_e_and_zero() {
    let min_ord = f64::next_up(0.0).log10().floor() as i32;
    let max_ord = -1;

    for j in (min_ord + 1)..=max_ord {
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
            assert_ulps_eq!(
                lambert_wm1(z),
                lambert_wm1_reference(z),
                epsilon = 0.0,
                max_ulps = W_MAX_ULPS + 1
            );
        }
    }

    for z in Uniform::new_inclusive(SMALLEST_F64_IN_DOMAIN, -0.1)
        .unwrap()
        .sample_iter(SmallRng::seed_from_u64(SEED))
        .take(RANDOM_TEST_SIZE)
    {
        assert_ulps_eq!(
            lambert_wm1(z),
            lambert_wm1_reference(z),
            epsilon = 0.0,
            max_ulps = W_MAX_ULPS + 1
        );
    }
}
