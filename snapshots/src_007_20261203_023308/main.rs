// main.rs
// Date: Wed Dec 02 2026
// Educational and Practice Rust Programming Language Code

// Project: Learning Trait in Rust Programming Language
// Goal: ...
// Dependency: Depend on the src/lib.rs

// Kernel Version: 7.3.4-300.fc45.x86_64

// rustc 1.102.0-nightly (6c709eb42 2026-11-25)
// binary: rustc
// commit-hash: 6c709eb428d472a3c3d93681c1ba37d44a1c27cf
// commit-date: 2026-11-25
// host: x86_64-unknown-linux-gnu
// release: 1.102.0-nightly
// LLVM version: 23.1.6

// cargo 1.102.0-nightly (ae8f06eb4 2026-11-21)
// release: 1.102.0-nightly
// commit-hash: ae8f06eb41b8c4a534d0f280f1b9d287f45ead73
// commit-date: 2026-11-21
// host: x86_64-unknown-linux-gnu
// libgit2: 1.9.6 (sys:0.21.0 vendored)
// libcurl: 8.21.0-DEV (sys:0.4.90+curl-8.21.0 vendored ssl:OpenSSL/3.6.3)
// ssl: OpenSSL 3.6.3 9 Jun 2026
// os: Fedora 45.0.0 [64-bit]

use std::fmt::Display;
use std::ops::Add;
use std::ops::Mul;

use rust_trait::DoubleNumber;
use rust_trait::Math;

fn main() {
    println!("\n");

    let tc = triple_calc();
    let result = tc.add_mul_add();
    println!("value of result is: {result}");

    println!("\nThe End ...\n");
}

fn triple_calc<T>() -> impl Math<T>
where
    T: Add<Output = T> + Mul<Output = T> + Clone + Copy + Default + Display,
    DoubleNumber<u32>: Math<T>,
{
    let mut dbl_num: DoubleNumber<u32> = DoubleNumber::new();
    dbl_num.set_number_one(359);
    dbl_num.set_number_two(1793);
    dbl_num
}
