# Changelog

This file contains the changes to the crate since version 0.1.1.
This project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [2.4.3] - 2026-12-30

- `#![forbid]` slice indexing.
- Add a small example program that responds with the values of the two branches
 of the W function and the omega function at the given values.
- Update the `approx` dev-dependency from 0.7.0 to 0.7.2.

## [2.4.2] - 2026-12-28

- Documentation improvements.

## [2.4.1] - 2026-12-23

- Documentation improvements.

## [2.4.0] - 2026-12-23

- Add the `sp_wright_omega` function.
- Add the `wright_omegaf` function.
- Add `[must_use]` to `wright_omega`
 (all the other omega functions also have this).

## [2.3.1] - 2026-12-22

- Documentation improvements.
- Update the transitive dev-dependency on `serde`, `serde_core`,
 `serde_derive` and `pin-project-lite`.

## [2.3.0] - 2026-12-19

- Improve the accuracy and speed of the principal branch in the range
 -0.2 < z < 1.0.
- Change the name of `lambert_w0_exp` to `wright_omega`,
 but leave the old name as a deprecated and hidden alias.
- Speed up the Wright omega function by using Fukushima's method.

## [2.2.0] - 2026-12-12

- Add the function `lambert_w0_exp` which returns W0(e^z) without undue overflow.

## [2.1.14] - 2026-12-07

- Documentation improvements.

## [2.1.13] - 2026-11-28

- Documentation improvements.
- Update the `rand` dev-dependency.

## [2.1.12] - 2026-11-21

- Increase the accuracy of `lambert_w0` near zero from an error of 8 ulps to 7.
- CI improvements.

## [2.1.11] - 2026-11-20

- Documentation and code structure improvements.

## [2.1.10] - 2026-11-18

- Only try to use fused multiply-add instructions when the `std` feature is enabled.

## [2.1.9] - 2026-11-08

- Use a binary search instead of a linear search to find the correct rational approximation.
- Add benchmarks that check the performance for random inputs within each
 rational approximation.

## [2.1.8] 2026-11-07

- Fix the accuracy of `lambert_w0` in a region just above zero.
 The accuracy was 49 bits there, it is now 50.

## [2.1.7] - 2026-11-04

- Fix a bug where the complex W-functions can fail to converge when given a
 negative error tolerance.

## [2.1.6] - 2026-11-02

- Use fused multiply-add instructions when available on the target.
- Fix the plot example.

## [2.1.5] - 2026-11-01

- Actually exclude the file with the tests. The file name was misspelled in the
 last version.

## [2.1.4] - 2026-11-01

- Split the tests that operate on the big files with generated data from the ones
 that don't.
- Upload the integration tests that don't use the big data files to crates.io.

## [2.1.3] - 2026-11-01

- Approximate the principal branch of the W function as z - z^2 very close to zero.
- Documentation improvements.
- Add CodeQL analysis to CI.
- Improvements to the code organization of the test suite.

## [2.1.2] - 2026-10-30

- Documentation improvements.

## [2.1.1] - 2026-10-30

- Documentation improvements.

## [2.1.0] - 2026-10-30

- Improve the accuracy of the W-functions based on Fukushima's method close to
 the branch point.
- Documentation improvements.
- The functions now return `NAN` when given an input of `NEG_INV_E`,
 because the floating point value closest to -1/e is smaller than -1/e.
 The new constants `SMALLEST_F64_IN_DOMAIN` and `SMALLEST_F32_IN_DOMAIN` are the
 smallest (most negative) values for which the W-functions in this crate return
 a real value.

## [2.0.8] - 2026-10-26

- Documentation improvements.

## [2.0.7] - 2026-10-26

- Documentation improvements.

## [2.0.6] - 2026-10-26

- Improve accuracy for inputs near zero on the principal branch.

## [2.0.5] - 2026-09-18

- Speed up the Lambert W functions that use Fukushima's method slightly
  (by up to 10 percent)
  by skipping an unnecessary multiplication by 0 in the implementation of
  Horner's method.
- Improvements to the integration tests.
- Update transitive dev-dependencies.

## [2.0.4] - 2026-07-11

- Update dev-dependencies.
- Update `codecov` action to version 7.
- Documentation improvements.
- Improvements in unit tests that fixes a future incompatibility.

## [2.0.3] - 2026-04-17

- Update the `rand` dev-dependency to version 0.10.1.

## [2.0.2] - 2026-04-16

- Add explicit permissions to the CI jobs.
- Update dev-dependencies.
- Documentation improvements.

## [2.0.1] - 2026-03-26

- Use [`kuva`](https://crates.io/crates/kuva) instead of [`plotters`](https://crates.io/crates/plotters/)
 as the plot backend in the plot example.
 This removes the need to install a system font package for every CI job that
 needs to compile the dev-dependencies on linux.
- Note the fact that the implementation uses SIMD vectorization for parts of the
 computation in the readme and the docs.
- Update transitive dev-dependencies.
- CI improvements.

## [2.0.0] - 2026-02-22 (pre-released as 2.0.0-beta.1 on 2026-02-13)

This release removes functionality that has been deprecated for several versions
and almost a year.

### Breaking changes

- The `LambertW` trait has been removed.
- The complex Lambert W functions now take an error tolerance parameter.

### Other changes

- Documentation improvements.
- Update transitive dev-dependencies.
- Update the copyright year to 2026.
- Update the `rand` dev-dependency from 0.9.2 to 0.10.0.
- Update transitive dependencies.

## [1.2.35-beta.1] - 2026-03-06

This version can be depended on if you use version 1 and want the improvements
from future releases of version 2, without the API break.

- Simply re-exports the functions from version 2.0.0 (see <https://github.com/dtolnay/semver-trick>).
 [`cargo-semver-checks`](https://github.com/obi1kenobi/cargo-semver-checks)
 flags this as an API-break, but that is a false detection: <https://github.com/obi1kenobi/cargo-semver-checks/issues/1586>.
- Updates transitive dev-dependencies.
- Documentation improvements.
- Update the copyright year to 2026.

## [1.2.34] - 2025-12-28

Some code in the crate used to contain explicit calls to `unwrap()` that should
always have been optimized away in theory.
A build script and the crate [`no-panic`](https://crates.io/crates/no_panic)
was used in CI to ensure that this was the case.
That code has now been rewritten to not need those `unwraps`,
and as a result this version:

- Forbids the `clippy::unwrap_used`, `clippy::expect_used`, `clippy::panic`, and
 `clippy::indexing_slicing` lints at the crate level,
- Removes the build script that was used to check for panics in CI.

This removes the audit burden due to a build script from users of the crate,
but retains most of the panic-proofness.

### Additional changes

- Update dev-dependencies.
- Update transitive dev-dependencies,
- Internal code structure improvements,
- Internal documentation improvements.

## [1.2.33] - 2025-12-01

- Remove the use of LaTeX in the crate README. It doesn't look good on crates.io.

## [1.2.32] - 2025-12-01

- Lint for undocumented items, and catch such cases in CI.
- Update transitive dev-dependencies.
- Use native Markdown references in the documentation of the individual functions.
- Add more information about the special cases and edge cases to the
 documentation of the functions.
- Write the epsilon values in the doc examples of the `sp_lambert_w*` function
 such that their origin is clearer.
- Update the `criterion` dev-dependency to version 0.8.0.

## [1.2.31] - 2025-10-16

- Add `inline` annotations to the math functions. This lets us keep the speedup
 that inlining grants on the target platform and CPU that I can test on,
 but lets the compiler have more of a say if it thinks
 that there should not be inlining on some other target or platform compared to
 `inline(always)`, which is what was used before version 1.2.29.
- Internal code improvements.

## [1.2.30] - 2025-10-14

- Move the check for `NAN` last so that most function calls don't have to pay
 for it.

## [1.2.29] - 2025-10-14

- Add documentation tests to the public constants.
- Remove all `inline(always)` annotations.
 The compiler is probably better than me at determining if there should be
 intra-crate inlining.
 The decision to do inlining was based on benchmarks only on x86-64 on a fast
 CPU with a lot of cache,
 as such that decision wasn't based on enough data for me to feel sure of it in
 all situations.
- Add special handling of the case where the input to W_0 is 0.
- Add special handling of the case where the input is -1/e.
- Correct the SPDX license identifier in the file `sw0.rs`.
- Update transitive dependencies.

## [1.2.28] - 2025-09-26

- Keep the full precision coefficients from the paper in the source code without
 truncating away excessive precision. The numbers do not change in practice,
 but this makes it easier to compare with the paper.
- Improvements to documentation.
- CI improvements.
- Update transitive dev-dependencies.

## [1.2.27] - 2025-09-15

- Return early from the complex Lambert W functions
 if the answer is computed to be NaN or infinity.
- Hide license section on docs.rs to not take up so much space for
 someone just reading the docs.
- Update transitive dev-dependencies.
- Improvements to documentation.

## [1.2.26] - 2025-09-01

- Return early from the complex Lambert W functions
 if the iterations get stuck in a loop.
- Use a better expression for the iteration step in the complex Lambert W functions
 that remains accurate closer to poles.
- Increase the maximum number of iterations in the implementation of the complex
 Lambert W functions such that it has a chance to converge for more extreme inputs.
- Use a relative error of floating point epsilon instead of a constant value of
 10^(-30) for the error tolerance in the complex Lambert W functions.
- Improve the description about where the complex Lambert W functions
 can be inaccurate in the docs.
- Use the native Markdown reference functionality for the References section
 of the readme.
- Link to the license files that are stored on docs.rs when the documentation
 is read on docs.rs.

## [1.2.25] - 2025-08-15

- Don't package the benchmarks or examples to crates.io.
- Update `criterion` dev-dependency to 0.7.0.
- Update transitive dev-dependencies.
- Use caching to speed up CI.
- Run the scheduled CI jobs on macOS and Windows as well.
- Skip installing the unneeded `jq` library in CI.
- Minor improvements to the benchmarks CI job.

## [1.2.24] - 2025-06-10

- Link to crate pages on crates.io when on crates.io and on docs.rs when on docs.rs.

## [1.2.23] - 2025-06-10

- Remove the Back to Top button on docs.rs since it doesn't work without the header.

## [1.2.22] - 2025-06-10

- Updated the criterion dev-dependency.
- Internal code structure improvements.
- Documentation improvements.
- Hide the crate name, badges, and license sections of the readme on docs.rs.

## [1.2.21] - 2025-05-14

- Included more digits in the omega constant for clarity.

## [1.2.20] - 2025-05-14

- Updated the copyright year in the source files to 2025.

## [1.2.19] - 2025-05-12

- Corrected a bug that made the secondary branch functions return `NAN`
 for inputs of 0, when the correct value is -infinity.

## [1.2.18] - 2025-05-11

- Updated the year in the license files to 2025.
- Documentation improvements.
- Updated transitive dev-dependencies.

## [1.2.17] - 2025-05-01

- Excluded unneeded files from being packaged to crates.io.
- Updated transitive dev-dependencies.

## [1.2.16] - 2025-04-27

- Enabled documentation of dependencies in the documentation CI job in order to
 find broken cross-crate doc-links.
- Added a header comment with an SPDX-License-Identifier to every source file.
- Added an OpenSSF best practices badge. Probably not relevant for a project
 this small, but it was fun to do!
- Added more exhaustive information in the log of the semver-checks CI job

## [1.2.15] - 2025-04-26

- Added a note to the readme that the implementation of Fukushima's method is
 simple enough that if the input is known at compile time the optimizer can
 often evaluate the entire function at compile time as well.
 Every input I have tried on opt-level 3 has succeeded. For an example, see
 [this compiler explorer link](https://godbolt.org/#z:OYLghAFBqd5QCxAYwPYBMCmBRdBLAF1QCcAaPECAMzwBtMA7AQwFtMQByARg9KtQYEAysib0QXACx8BBAKoBnTAAUAHpwAMvAFYTStJg1DEArgoKkl9ZATwDKjdAGFUtEywYgArADZSjgBk8BkwAOXcAI0xiEB8AZlIAB1QFQjsGFzcPbz9k1NsBIJDwliiY%2BMtMawKGIQImYgJM909fSur0uoaCIrDI6NiE827m7Lbhxt6SssGASktUE2Jkdg4qBgBqYiYasQB9KhMGG3SAUjinNAZzDdCQDbM8AC9MUg2rm4ARe8eX8%2BwIKcNABBDZgjbqDZUHzSIGg8EMdzRHYkPZoTBUGjIPCMAgKe6nLwAIWhknORNuhM%2BpDh4I2WAYqBYwRRxDRqAxWJxgnxG0JJJh5I2nypNJBsw2AFp/lCYXyAOxE2ng%2BgEDaItjbIjEPlxT7qpFa1HozF4bG4hTKulggB0wSIe0I0Qgsyt1ptxEwADcXW66Tb%2BLR0BANDaNG9TvKnAp3G8TVRI04NjGWBsAFQQvkAJgp8ddcSVIOt4LdqvpjCZLO1uv1DMrzG17M5Zu5eL94LtglQjoIztdReLGw93t9A%2BLAdcwdD4YV0dj7w5mMTyfc6czpxzC85%2BcLwLdGuR1YA9OXGcyGyQ4ZGRSC4Uf7xsnsga4/sxSuEfMHD1vSAO4aZAICfe5SQlaU4mwWVJAVXc6TwKhH2fc4k2nGD2zBUkQBAUJgVCN1rw2KolA2eDEN1Jxzn1LgbUkLgsz2eUNHlPYvCkFis2YyQfC8PYs0wLgNGgyNYMHB8AEkwA4L1MA2JgvVQPAsHQDZEhMAhbCMWTaFoDYCAQGTUD06INgibZjn0hQSK7XT9MI1RWESegNloYIAGsrI2EgsB1Ih1UMjYWCYVyZMIZNUGchpgEwG10I2B8ABVbM9QLgmCYATLM5AEBIyyBAMhCjIClI1TQFhHLNHZMGU0zDCyzBcoK2yvA0EzQqYRJEmIVBVDwQKak8hCAHU9havTFmABAxXhYsHyYSzQrUuhnnqmyZIbJYxGc1BgAaQgEFTVBGpChhVIIGKx2tI5esczA2EEKqwEgHd8PlfUiJChCn3IqCsLE0IADE/rE%2BKAE00IuuktXSfZDmOGpAQhwcnxtWgGBdKbB2tflYsxyVQx8LgeKkSQ9jogAOUmON4gBOZi/Bxwd8flamGOpuJSY0Lg9jiOIfG5jQWYSBni2nMmWZ8MmeLiLx2cYkmvElvYyazDHMcZsNOZYmE9kkamSakCm4mpim2bJ1W1eteUbXlOISep6mNFJsnmLJrg6d5zBJXpxGLeorMxdJ7X5S8EmfB8Fm9fZrxPbN4XLbDAONDieivGNpXae5129h8T26PNi3wWpm0ydovZaZZpP2ckKnab4yUuG96a1dFOPsZ9tXqPzguNmnDO4g0R2s3iBiBJ1zXJFhdvMenTWCcd3nmI4kmS5JrMNEb7u6St5WSfleV9YH/nmPlT2N83sE/b1suh9J/v0%2BYrhbezmOu4Lq2BYp8Ouborm2dXsm4i5xVnHOkRcS70R8P7FigleJZnonLXOZ9z71xtKnPmnNd5Zh4kPR2PgNA8RzpKLMk8m6Yxbu3fsTcCLvXBqQ8EmEQB/UBqEYGIMXo3j3K9K8IIfwGFKNEAgex/xARAjCMCMpSS0LpOgf8gEnhvg2NRFqJ40Ceiwgwj4eIsLYEodebhwIEoIDwJZUqiQ6ArV8kwZMaUnJzSUKUWgABPKy5hTAnAEJ5TYqBEgEElPQaSOksyyQYMpJgERUDSUeneE8AB5LxPjnLeiqIomyxioRHHcZsMQChwpRFKitKxqQjC2IUPYiITiXEEDcTUKaD4IhqVkltNUh1PJGR1EcEIVUqoLiwDlRJVA1TBFkpZX8VRaDnWBKpCIUJNiaL2N6fYmB7JlXoC6KUEi5TCVLKwMogjhEMIALLAgABpxQ2FmMMuiuEgg4PMWgnAvC8E8BwLQpBUCcAAEpmDVDkpYKxsxxB4KQAgmhbnzFct4GeTEZYCwnvKLgZM/D3I4JIJ5oK3mcF4PicMIKXm3NIHAWASBTHmLIBQCAJL6AxGIAivBfA6C9mIPiCAER0URBZMQRxnAgXsuYJymJERtCYBsNy3gpU7oEDiU49FWB6nACcGIWg%2BJuC8CwIFYpqxXn4E9CcaSyrXlLOFWpVYQL7RVHRS5GqnKXBYHRVU3qorSDSWIOEpQnxbqGGAC5IwoL5hUAMMABQAA1HEv4YmJEYI6/gggRBiHYFIGQghFAqHUHi0gugVYGB9aYcw%2Bg8ARHxE9N5Pj0jKslEmbxvj/FVEolmXgETojEEUvVeAEBmBsBAFVNIAgnViBMKsNeWYeDzDbawdgDQsq9rcOwVQiLs6SElEcVyjJfwMD8cEEwqhJTAERLMeYiRDBhDHZwWdfMYSLuXagVd67ERbp3SYDYEAc0EGfNRRFlysVVGFTUBwITRieC4P4EJUx%2BgxEA3kbtGRXAtD0BBmoIH%2BFgfaN%2Bzo9RGj/r0FYFDAguiTGCH0RDmG0NNGg9kQDEwej4emAMLg8xfnLHjXch5aK03vI4Ke%2BdF6V1ru9Zu7diJH3PtfcXHwH7gW%2BvmPpJg3lKDgpALrG09tqbEPDvgrw/tCb6E4Ki0gzzXlsaxSAHFEmtMcDrbp9FBnxN4r3U66IqR7CSCAA%3D).
- Documentation improvements.
- Updated transitive dev-dependencies.

## [1.2.14] - 2025-04-17

- Internal documentation improvements.

## [1.2.13] - 2025-04-15

- Documentation improvements.

## [1.2.12] - 2025-04-15

- Small improvements to the implementation of the complex Lambert W functions.

## [1.2.11] - 2025-04-13

- Documentation improvements.

## [1.2.10] - 2025-04-09

- Fixed a bug that could result in incorrect outputs from the complex `lambert_w`
 and `lambert_wf` functions near 0 on branch 1.
- Added an assertion to the first example in the readme that the computed
 omega constant has the claimed properties.
- Internal code improvements.

## [1.2.9] - 2025-04-04

- Show the import from the `approx` crate in the doc-examples of the functions.
- Test the crate on multiple operating systems in CI.

## [1.2.8] - 2025-04-04

- Internal code structure improvements.
- Internal doc improvements.
- Update transitive dev-dependencies.

## [1.2.7] - 2025-04-03

- Internal code improvements.
- Internal doc improvements.
- Improvements to CI.

## [1.2.6] - 2025-04-03

- Internal code improvements.
- Internal doc improvements.
- Update transitive dev-dependencies.

## [1.2.5] - 2025-03-25

- Remove `libm` as a direct dependency.
 It is only used through the `num-traits` and `num-complex` crates now.
- Updated transitive dev-dependencies.

## [1.2.4] - 2025-03-23

- Improvements to docs.
- Return early in the complex-valued functions if we know we will not be able to
 compute an answer

## [1.2.3] - 2025-03-23

- Improvements to docs.

## [1.2.2] - 2025-03-23

- Improvements to docs.

## [1.2.1] - 2025-03-23

- Internal improvements to the implementation of the complex Lambert W functions.

## [1.2.0] - 2025-03-23

- Added a `f32` version of the complex valued Lambert W function.

## [1.1.0] - 2025-03-22

- Added an implementation that can compute any branch in the whole complex plane.
- Added the `must_use` attribute to all pure functions.
- Added the [`num-traits`](https://crates.io/crates/num-traits) and
 [`num-complex`](https://crates.io/crates/num-complex) crates to dependencies.
- Deprecated the `LambertW` trait, as this crate is not really the place for
 such API decisions to be made on behalf of others.
 It is also unclear how the trait should be defined given the newly introduced
 general implementation.
- Updated transitive dev-dependencies.

## [1.0.20] - 2025-03-15

- Updated transitive dev-dependencies.

## [1.0.19] - 2025-03-10

- Documentation improvements.

## [1.0.18] - 2025-03-09

- Made the error bounds in tests stricter and clearer.
- Made small improvements to the examples in the readme.
- Added a CI job that checks and builds the crate for targets without a standard
 library.
- Added a CI job that locks all dependencies to the oldest possible version according
 to `Cargo.toml` and then checks the crate.
- Added daily CI jobs that test the crate on nightly.
- Added the "no-std" category.
- Updated transitive dev-dependencies.

## [1.0.17] - 2025-02-17

- Clarified information in README.

## [1.0.16] - 2025-02-17

- Mentioned some interesting properties of the method in the readme.

## [1.0.15] - 2025-02-17

- Don't panic!
 Enabled static verification that this crate can not panic using the [`no-panic`](https://crates.io/crates/no_panic)
 crate.
 This does not affect any dependers, as `no-panic` is added as a dev-dependency.
- Added a CI job that uses the above to ensure no panics make it into the crate.
 This verification can also be run manually on a local copy of the crate by
 setting the environment variable `LAMBERT_W_ENSURE_NO_PANICS` to 1 and
 then running `cargo test --profile release-lto`.
- Implemented all the rational functions using a single generic function
  instead of several different hand made ones.
- Sped up the `semver-checks` CI job.
- Removed the "no_std" category from the crate, as it's already in the
 "no_std::no_alloc" category, which is a subset of "no_std".
- The text in the README is now also the crate documentation on docs.rs.
- Added tests of the functions on a large set of valid randomly generated inputs.
- Made the docs.rs badge use a different color and display the crate name
 instead of "passing".

## [1.0.14] - 2025-02-03

- Updated the dev-dependency on `rand` to v0.9.0.
- Added a CI job that compiles the benchmarks.
- Added a CI job that tests the crate on the Rust beta branch.
- Updated transitive dev-dependencies.

## [1.0.13] - 2025-01-14

- Removed the note about the accuracy on the trait functions,
 as that is different depending on the type that the trait is invoked on.
- Updated transitive dev-dependencies.

## [1.0.12] - 2025-01-12

- Noted the accuracy of the functions on the trait in the example.
- Improvements to CI jobs.
- Updated dev-dependencies.

## [1.0.11] - 2025-01-11

- Removed unnecessary import in `integration_tests.rs`.
- Improvements to CI jobs.

## [1.0.10] - 2025-01-09

- Moved unit tests to their own module.
- Corrected some information in code comments.
- Simplified `semver-checks` CI job.
- Made minor changes to the code of the plot example to show the
 function clearer in the final image.
- Note adherence to semver in this log.

## [1.0.9] - 2025-01-03

- Switched the way the crate depends on the standard library such that the
 implicit prelude is always the same.
- Sped up CI runs by using `taiki-e/install-action`.
- Added an example program that plots both branches of the function.

## [1.0.8] - 2024-12-26

- Fixed a bug where the principal branch functions would return NaN when given
 infinite input.

## [1.0.7] - 2024-12-19

- Moved tests to their own file.
- Made the accuracy of the tests clearer.

## [1.0.6] - 2024-12-12

- Added more unit tests that verify and showcase the accuracy of the
 functions also at the branch point.
- Verify the MSRV in CI using `cargo-msrv`.
- Check semver compatibility in CI using `cargo-semver-checks`.

## [1.0.5] - 2024-12-04

- Added a "References" section to the readme and docs.
- Added a "⬆️ Back to top" link to the end of the readme and docs, just after
 the references section.

## [1.0.4] - 2024-11-23

- Added the "No standard library" category to the crate.

## [1.0.3] - 2024-10-28

- Clarified that we do not depend on a specific `libm` patch version.
- Changed the `rust-version` field in `Cargo.toml` to 1.63
 since that is now the MSRV of `libm`.

## [1.0.2] - 2024-10-27

- Updated `libm` dependency.

## [1.0.1] - 2024-10-24

- Documentation improvements.

## [1.0.0] - 2024-10-11

First stable version! 🎉

- Removed the `estrin` feature.
 If it was activated anywhere in the dependency tree the crate became less
 accurate for all users without them being able to do anything about it
 (as the compiler assumes that features are additive).
- Removed the `24bits` and `50bits` features. Their only use was to reduce binary
 size and speed up compile time by letting the user skip compilation of parts
 of the crate if they didn't use them. However, the crate is small and very quick
 to compile, and the unused code should be removed during dead code elimination
 anyway.

## [0.5.9] - 2024-10-05

- Added the `LambertW` trait that lets the user call the Lambert W functions
 with postfix notation.

## [0.5.8] - 2024-09-07

- Documentation improvements.

## [0.5.7] - 2024-09-06

- Documentation improvements.

## [0.5.6] - 2024-09-02

- Documentation improvements.

## [0.5.5] - 2024-09-02

- Documentation improvements.

## [0.5.4] - 2024-09-02

- Added `lambert_w0f` and `lambert_wm1f` functions that evaluate the 24-bit accurate
 approximation on 32-bit floats (though the approximation is expected to be
 slightly less accurate then).

## [0.5.3] - 2024-08-09

- Documentation improvements.

## [0.5.2] - 2024-08-06

- Documentation improvements.

## [0.5.1] - 2024-08-06

- Added `std` and `libm` features to match the features on the optional
 dependency `fast_polynomial`.
- Made the crate `no_std` with a dependency on [`libm`](https://crates.io/crates/libm)
 by default. The crate can be made to depend on the standard library instead of
 `libm` by disabling default features and enabling the `std` feature. This can
 result in a performance gain.

## [0.5.0] - 2024-08-05 [YANKED]

Yanked because 0.5.1 adds a default feature that hides previously included
behavior.
Therefore, upgrading from 0.5.0 to 0.5.1 was a breaking change if the user
had disabled default features. By yanking this version the breaking change
happens when upgrading from 0.4.4 to 0.5.1, which requires an intentional
choice by the user, and won't happen automatically with `cargo update` as before.

### Breaking changes

- Removed the last underscore in function names. E.g. `lambert_w_0` is renamed
 to `lambert_w0`. This makes them easier to type and the new names are similar
 to the names given to these functions in libraries in other languages.

## [0.4.4] - 2024-08-02

- Documentation improvements.
- Updated the optional `fast_polynomial` dependency.

## [0.4.3] - 2024-08-02

- Corrected a mistake in doc information.

## [0.4.2] - 2024-08-01

- Corrected a mistake in doc information.

## [0.4.1] - 2024-08-01

- Added the optional `estrin` feature that computes the Lambert W function faster
 on modern hardware by using [Estrin's scheme](https://en.wikipedia.org/wiki/Estrin's_scheme)
 to evaluate the polynomials in the rational functions.
 May result in slight numerical instability, which can be reduced if the target
 CPU has fused multiply-add instructions.
- Lowered the MSRV to 1.60.0.
- It is no longer a forced `compile_error!` to disable both the `24bits` and
 `50bits` features.
- Documentation improvements.

## [0.4.0] - 2024-07-31

### Breaking changes

- Made the Lambert W functions return `f64::NAN` when given inputs outside their
 domain. This is in line with how it is usually handled in the standard library.

### Other changes

- Now exports the constants `NEG_INV_E` and `OMEGA`.

## [0.3.0] - 2024-07-29

### Breaking changes

- Removed the `fast` and `accurate` modules and instead export the functions directly.
- Add sp_* prefix to the 24 bit versions.

## [0.2.6] - 2024-07-29

- Minor documentation improvements.

## [0.2.5] - 2024-07-29

- Corrected the domain bounds in the function documentation strings.
- Other minor documentation improvements.

## [0.2.4] - 2024-07-28

- Documentation improvements.

## [0.2.3]  - 2024-07-28

- Documentation improvements.

## [0.2.2]

- Documentation improvements.

## [0.2.1] - 2024-07-28

- Added GitHub repository badge to `README.md`.

## [0.2.0] - 2024-07-28

### Breaking changes

- The Lambert W functions now return an `Option` instead of a `Result`
 with custom error types.

### Other changes

- The `fast` module is behind the (enabled by default) feature flag `24bits`.
- The `accurate` module is behind the (enabled by default) feature flag `50bits`.
