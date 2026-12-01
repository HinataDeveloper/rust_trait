// main.rs
// Date: Mon Nov 30 2026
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

use rust_trait::Calculate;
use rust_trait::Math;

fn main() {
    println!("\n");

    let mut calc: Calculate<i32> = Calculate::new();
    calc.set_x(59);
    calc.set_y(31);

    let add_result = calc.add();
    let mul_result = calc.mul();
    let ama_result = calc.add_mul_add();

    println!("result of add is: {add_result}");
    println!("result of multiply is: {mul_result}");
    println!("result of add, multiply, add is {ama_result}");

    println!("\nThe End ...\n");
}
