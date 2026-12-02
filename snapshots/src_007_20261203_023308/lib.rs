// lib.rs
// Date: Wed Dec 02 2026
// Educational and Practice Rust Programming Language Code

// Dependency: No dependency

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

use std::{
    fmt::Display,
    ops::{Add, Mul},
};

pub trait Math<T>
where
    T: Add<Output = T> + Mul<Output = T> + Clone + Copy + Default + Display,
{
    fn add_mul_add(&self) -> T;
}

#[derive(Debug)]
pub struct DoubleNumber<T> {
    number_one: T,
    number_two: T,
}

impl<T> Default for DoubleNumber<T>
where
    T: Add<Output = T> + Mul<Output = T> + Clone + Copy + Default + Display,
{
    fn default() -> Self {
        Self {
            number_one: Default::default(),
            number_two: Default::default(),
        }
    }
}

impl<T> DoubleNumber<T>
where
    T: Add<Output = T> + Mul<Output = T> + Clone + Copy + Default + Display,
{
    #[must_use]
    pub fn new() -> Self {
        Self {
            number_one: T::default(),
            number_two: T::default(),
        }
    }

    #[must_use]
    pub const fn new_from(number_one: T, number_two: T) -> Self {
        Self {
            number_one,
            number_two,
        }
    }

    pub const fn set_number_one(&mut self, number_one: T) {
        self.number_one = number_one;
    }

    pub const fn set_number_two(&mut self, number_two: T) {
        self.number_two = number_two;
    }

    #[must_use]
    pub const fn number_one(&self) -> T {
        self.number_one
    }

    pub const fn number_two(&self) -> T {
        self.number_two
    }
}

impl<T> Math<T> for DoubleNumber<T>
where
    T: Add<Output = T> + Mul<Output = T> + Clone + Copy + Default + Display,
{
    fn add_mul_add(&self) -> T {
        let add = self.number_one + self.number_two;
        let mul = self.number_one * self.number_two;
        add + mul
    }
}
