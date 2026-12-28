<div class = "rustdoc-hidden">

# lambert_w

[![Crates.io Version](https://img.shields.io/crates/v/lambert_w?logo=rust)](https://crates.io/crates/lambert_w)
[![Docs.rs Documentation](https://img.shields.io/badge/docs.rs-lambert__w-66c2a5?logo=docs.rs)](https://docs.rs/lambert_w/latest/lambert_w/)
[![Github Repository Link](https://img.shields.io/badge/github-JSorngard%2Flambert__w-8da0cb?logo=github)](https://github.com/JSorngard/lambert_w)
[![GitHub Actions Workflow Status](https://img.shields.io/github/actions/workflow/status/JSorngard/lambert_w/rust.yml?logo=github&label=CI)](https://github.com/JSorngard/lambert_w/actions/workflows/rust.yml)
[![Code Coverage](https://codecov.io/gh/JSorngard/lambert_w/graph/badge.svg?token=F61FO63ZKW)](https://codecov.io/gh/JSorngard/lambert_w)
[![OpenSSF Best Practices](https://www.bestpractices.dev/projects/10491/badge)](https://www.bestpractices.dev/projects/10491)

</div>

This crate provides fast and accurate evaluation of the real valued parts of the
principal and secondary branches of the [Lambert W function](https://en.wikipedia.org/wiki/Lambert_W_function),
the inverse of x·e<sup>x</sup>,
with an extended version of the method of Toshio Fukushima[^1].
The execution speed is of the same order as computing the natural logarithm,
and the accuracy is either 24 or 50 bits depending on user choice.
This crate also provides a slower iterative evaluation method for all branches
on the complex plane.

The crate is `no_std` compatible, but can optionally depend on the standard
library through features for a potential performance gain.

## Method and implementation

Fukushima's method does not allocate, recurse, or iterate.
It works by approximating the W function as a piecewise minimax rational function
where each piece takes a transformation of the input as its argument.

The implementation uses conditional switches on the input value, followed by
either a square root (and possibly a division) or a logarithm.
Then it performs a series of additions and multiplications by constants from a
look-up table, and finishes the calculation with a division.

This implementation is simple enough that if the input argument
is known at compile time the optimizer can often evaluate the entire function
at compile time as well.

This crate deviates from Fukushima's method close to zero on the principal branch,
where a different minimax rational function is used instead to improve the accuracy.

## Accuracy

This crate provides two approximations of each branch, a more accurate one
with 50 bits of accuracy (implemented on 64-bit floats) and a faster one with 24
bits (implemented on 32- and 64-bit floats). The one with 50 bits of accuracy
uses higher degree polynomials in the rational functions compared to the one
with only 24 bits, and thus larger lookup tables.

This crate can evaluate the approximation with 24 bits of accuracy on
32-bit floats, even though it is defined on 64-bit floats in Fukushima's paper.
This results in an accuracy reduction to 20-23 bits far from the branch point,
and lower still close to it. If this accuracy reduction is unacceptable you
can use the 64-bit functions with 24 bits of accuracy and cast the result to `f32`.

## Examples

Compute the value of the
[omega constant](https://en.wikipedia.org/wiki/Omega_constant) with the
principal branch of the Lambert W function:

```rust
use lambert_w::lambert_w0;
use approx::assert_ulps_eq;

let Ω = lambert_w0(1.0);

assert_ulps_eq!(Ω, 0.567143290409783873, epsilon = 0.0, max_ulps = 1);
```

Here the answer is asserted to be within at most one ULP from the closest `f64`
to the true answer. One ULP lets the answer be one floating point value "off"
the true answer. The function `lambert_w0` in the example above (and `lambert_wm1`
as well) guarantee at least 50 bits of accuracy,
which means that the result can be at most 2<sup>53 - 50</sup> - 1 = 7 ULPs off
the float closest to the true answer.
The examples in the documentation of this crate will accept the smallest error
that passes the test.

Evaluate the secondary branch of the Lambert W function at -ln(2)/2:

```rust
use lambert_w::lambert_wm1;

let mln4 = lambert_wm1(-f64::ln(2.0) / 2.0);

assert_eq!(mln4, -f64::ln(4.0));
```

This example happend to not have any error, in those cases we use `assert_eq!`.

Do it on 32-bit floats:

```rust
use lambert_w::{lambert_w0f, lambert_wm1f};
use approx::assert_ulps_eq;

let Ω = lambert_w0f(1.0);
let mln4 = lambert_wm1f(-f32::ln(2.0) / 2.0);

assert_ulps_eq!(Ω, 0.56714329, epsilon = 0.0, max_ulps = 1);
assert_ulps_eq!(mln4, -f32::ln(4.0), epsilon = 0.0, max_ulps = 1);
```

The implementation can handle extreme inputs just as well:

```rust
use lambert_w::{lambert_w0, lambert_wm1};
use approx::assert_ulps_eq;

let small = lambert_wm1(-f64::MIN_POSITIVE);
let big = lambert_w0(f64::MAX);

assert_ulps_eq!(small, -714.9686572379665, epsilon = 0.0, max_ulps = 2);
assert_ulps_eq!(big, 703.2270331047702, epsilon = 0.0, max_ulps = 2);
```

Evaluate the [Wright ω function](https://en.wikipedia.org/wiki/Wright_omega_function),
related to the W function as ω(z) = W<sub>0</sub>(e<sup>z</sup>), also with
Fukushima's method[^2]:

```rust
use lambert_w::wright_omega;
use approx::assert_ulps_eq;

let ω = wright_omega(1000.0);

assert_ulps_eq!(ω, 993.09916947238910, epsilon = 0.0, max_ulps = 1);
```

The macros in the examples above that compare floating point values are from the
[`approx`][] crate, and are used in the documentation examples of this crate.

### Arbitrary branches in the complex plane

Functions are provided that can evaluate any arbitrary branch of the W function
at any arbitrary complex input to a given error tolerance:

```rust
use lambert_w::{lambert_w, lambert_wf};

// W_10(2.5 - 3i) with an error tolerance of at most floating point epsilon.
let w10 = lambert_w(10, 2.5, -3.0, f64::EPSILON);

assert_eq!(w10, (-2.738728537647321, 60.33964127931528));

// Same but 32-bit
let w10f = lambert_wf(10, 2.5, -3.0, f32::EPSILON);

assert_eq!(w10f, (-2.7387285, 60.33964));
```

These functions use Halley's method to iteratively compute a solution.
While this method is more general than the other provided functions,
it can be up to two orders of magnitude slower than them for comparable inputs.

## Features

One of the below features must be enabled:

`libm` *(enabled by default)*: use the [`libm`][]
crate to compute square roots and logarithms during function evaluation.
Does nothing if the `std` feature is enabled.

`std`: use the standard library to compute square roots and logarithms for a
potential performance gain.
When this feature is disabled the crate is `no_std` compatible.

<div class = "rustdoc-hidden">

## License

This project is dual-licensed under either of

* Apache License, Version 2.0
   ([LICENSE-APACHE.txt](LICENSE-APACHE.txt) or <http://www.apache.org/licenses/LICENSE-2.0>)
* MIT license
   ([LICENSE-MIT.txt](LICENSE-MIT.txt) or <http://opensource.org/licenses/MIT>)

at your option.

## Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.

</div>

[`approx`]: https://crates.io/crates/approx
[`libm`]: https://crates.io/crates/libm

## References

[^1]: Toshio Fukushima. **Precise and fast computation of Lambert W function by piecewise minimax rational function approximation with variable transformation**.
DOI: [10.13140/RG.2.2.30264.37128](https://doi.org/10.13140/RG.2.2.30264.37128). November 2020.

[^2]: Toshio Fukushima, **Fast computation of Wright ω function by piecewise minimax rational function approximation**, DOI: [10.13140/RG.2.2.27086.28481](https://doi.org/10.13140/RG.2.2.27086.28481), October 2020,
