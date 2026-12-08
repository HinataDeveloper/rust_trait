// main.rs
// Date: Tue Dec 08 2026
// Educational and Practice Rust Programming Language Code

// Project: Learning Trait in Rust Programming Language
// Goal: ...
// Dependency: Depend on the src/lib.rs

// Kernel Version: 7.3.7-300.fc45.x86_64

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

use rust_trait::Pair;
use rust_trait::Person;
use rust_trait::StructMmember;
use rust_trait::User;

fn main() {
    println!("\n");

    let pair_one = Pair {
        first: 321_654,
        second: 3_216.321_654,
    };

    let user_one = User {
        id: 100_003,
        password: String::from("321654987"),
        username: String::from("@Raphael"),
    };

    let person_one = Person {
        id: 300_002,
        first_name: String::from("Raphael"),
        last_name: String::from("Willson"),
        age: 96,
    };

    details(&pair_one);
    println!("~~~~~~~~~~~~~~~~~~~");

    details(&user_one);
    println!("~~~~~~~~~~~~~~~~~~~");

    details(&person_one);
    println!("~~~~~~~~~~~~~~~~~~~");

    println!("\nThe End ...\n");
}

fn details(object: &impl StructMmember) {
    object.show_struct_member();
}
