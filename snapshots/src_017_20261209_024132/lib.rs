// lib.rs
// Date: Wed Dec 09 2026
// Educational and Practice Rust Programming Language Code

// Dependency: No dependency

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

use std::fmt::Display;

#[derive(Debug, Default)]
pub struct Pair<T> {
    first: T,
    second: T,
}

impl<T> Pair<T>
where
    T: Default,
{
    #[must_use]
    pub fn new() -> Self {
        Self {
            first: T::default(),
            second: T::default(),
        }
    }

    #[must_use]
    pub const fn new_from(first: T, second: T) -> Self {
        Self { first, second }
    }

    pub fn set_first(&mut self, first: T) {
        self.first = first;
    }

    pub fn set_second(&mut self, second: T) {
        self.second = second;
    }

    #[must_use]
    pub const fn first(&self) -> &T {
        &self.first
    }

    #[must_use]
    pub const fn second(&self) -> &T {
        &self.second
    }
}

impl<T> Display for Pair<T>
where
    T: Default + Copy + Display,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[first:{}, second:{}]", self.first(), self.second())
    }
}

impl<T: Display + PartialOrd> Pair<T> {
    pub fn comparison(&self) {
        if self.first > self.second {
            println!("{} is greater than {}", self.first, self.second);
        } else if self.second > self.first {
            println!("{} is greater than {}", self.second, self.first);
        } else {
            println!("{} and {} are equals", self.first, self.second);
        }
    }
}
