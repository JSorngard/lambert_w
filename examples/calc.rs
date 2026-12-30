// Copyright 2026 Johanna Sörngård
// SPDX-License-Identifier: MIT OR Apache-2.0

//! This example is intended to be ran more than studied.
//! It computes the two branches of the Lambert W function and the Wright omega function for the given inputs.

use lambert_w::{lambert_w0, lambert_wm1, wright_omega};

use clap::Parser;

/// This program takes in a list of floating point numbers separated by spaces
/// and prints the values of the two branches of the Lambert W function and the Wright omega function at those values.
#[derive(Parser, Debug)]
#[command(version = "0.1.0", about)]
struct Args {
    #[arg(num_args = 1.., allow_hyphen_values = true, required = true)]
    values: Vec<f64>,
}

fn main() {
    let messages: Box<[String]> = Args::parse()
        .values
        .into_iter()
        .map(|z| {
            format!(
                "At z = {z:?}\nW_0 = {:?}\nW_-1 = {:?}\nω = {:?}\n",
                lambert_w0(z),
                lambert_wm1(z),
                wright_omega(z)
            )
        })
        .collect();

    print!("{}", messages.join("\n"));
}
