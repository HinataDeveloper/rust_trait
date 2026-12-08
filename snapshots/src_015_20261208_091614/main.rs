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

use rust_trait::Person;
use rust_trait::YearOfBirth;

fn main() {
    println!("\n");

    let rpm = Person::new;

    let mut raphael = rpm();
    raphael.set_id(1_000_036);
    raphael.set_first_name("Raphael");
    raphael.set_last_name("Williams");
    raphael.set_age(55);

    println!("Raphael details is: {raphael}");
    year_of_birth(&raphael);

    println!("\nThe End ...\n");
}

// using trait as trait bound.
fn year_of_birth<T: YearOfBirth>(item: &T) {
    println!("year of birth is: {}", item.calc_year_of_birth());
}
