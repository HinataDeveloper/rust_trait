// lib.rs
// Date: Mon Nov 30 2026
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

use std::ops::{Add, Mul};

pub trait Math<T>
where
    T: Add<Output = T> + Mul<Output = T> + Clone + Copy,
{
    fn add(&self) -> T;
    fn mul(&self) -> T;
    fn add_mul_add(&self) -> T {
        let add_result = self.add();
        let mul_result = self.mul();
        add_result + mul_result
    }
}

#[derive(Debug, Default, Clone)]
pub struct Calculate<T> {
    x: T,
    y: T,
}

impl<T> Calculate<T>
where
    T: Add<Output = T> + Mul<Output = T> + Clone + Copy + Default,
{
    #[must_use]
    pub fn new() -> Self {
        Self {
            x: T::default(),
            y: T::default(),
        }
    }

    #[must_use]
    pub const fn new_from(x: T, y: T) -> Self {
        Self { x, y }
    }

    pub const fn set_x(&mut self, x: T) {
        self.x = x;
    }

    pub const fn set_y(&mut self, y: T) {
        self.y = y;
    }

    #[must_use]
    pub const fn get_x(&self) -> T {
        self.x
    }

    #[must_use]
    pub const fn get_y(&self) -> T {
        self.y
    }
}

impl<T> Math<T> for Calculate<T>
where
    T: Add<Output = T> + Mul<Output = T> + Clone + Copy,
{
    fn add(&self) -> T {
        self.x + self.y
    }

    fn mul(&self) -> T {
        self.x * self.y
    }
}
