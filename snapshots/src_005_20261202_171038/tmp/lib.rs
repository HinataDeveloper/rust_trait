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
    ops::{Add, Div, Mul, Sub},
};

pub trait MyAdd<T>
where
    T: Add<Output = T> + Copy + Clone + Default + Display,
{
    fn add(&self) -> T;
}

pub trait MySub<T>
where
    T: Sub<Output = T> + Copy + Clone + Default + Display,
{
    fn subtract(&self) -> T;
}

pub trait MyMul<T>
where
    T: Mul<Output = T> + Copy + Clone + Default + Display,
{
    fn multiply(&self) -> T;
}

pub trait MyDiv<T>
where
    T: Div<Output = T> + Copy + Clone + Default + Display,
{
    fn divide(&self) -> T;
}

// --------------------------------------------------------
#[derive(Debug, Default, Clone, Copy)]
pub struct DblNumOne<T> {
    number_one: T,
    number_two: T,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct DblNumTwo<T> {
    number_one: T,
    number_two: T,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct DblNumThree<T> {
    number_one: T,
    number_two: T,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct DblNumFour<T> {
    number_one: T,
    number_two: T,
}

// DblNumOne --------------------------------------------------------

impl<T> MyAdd<T> for DblNumOne<T>
where
    T: Add<Output = T> + Copy + Clone + Default + Display,
{
    fn add(&self) -> T {
        self.number_one + self.number_two
    }
}

// ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

impl<T> DblNumOne<T>
where
    T: Clone + Copy + Default + Display,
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

// DblNumTwo --------------------------------------------------------

impl<T> MyAdd<T> for DblNumTwo<T>
where
    T: Add<Output = T> + Copy + Clone + Default + Display,
{
    fn add(&self) -> T {
        self.number_one + self.number_two
    }
}

impl<T> MySub<T> for DblNumTwo<T>
where
    T: Sub<Output = T> + Copy + Clone + Default + Display,
{
    fn subtract(&self) -> T {
        self.number_one - self.number_two
    }
}

// ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

impl<T> DblNumTwo<T>
where
    T: Clone + Copy + Default + Display,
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
// DblNumThree ------------------------------------------------------

impl<T> MyAdd<T> for DblNumThree<T>
where
    T: Add<Output = T> + Copy + Clone + Default + Display,
{
    fn add(&self) -> T {
        self.number_one + self.number_two
    }
}

impl<T> MySub<T> for DblNumThree<T>
where
    T: Sub<Output = T> + Copy + Clone + Default + Display,
{
    fn subtract(&self) -> T {
        self.number_one - self.number_two
    }
}

impl<T> MyMul<T> for DblNumThree<T>
where
    T: Mul<Output = T> + Copy + Clone + Default + Display,
{
    fn multiply(&self) -> T {
        self.number_one * self.number_two
    }
}

// ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

impl<T> DblNumThree<T>
where
    T: Clone + Copy + Default + Display,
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
// DblNumFour ------------------------------------------------------

impl<T> MyAdd<T> for DblNumFour<T>
where
    T: Add<Output = T> + Copy + Clone + Default + Display,
{
    fn add(&self) -> T {
        self.number_one + self.number_two
    }
}

impl<T> MySub<T> for DblNumFour<T>
where
    T: Sub<Output = T> + Copy + Clone + Default + Display,
{
    fn subtract(&self) -> T {
        self.number_one - self.number_two
    }
}

impl<T> MyMul<T> for DblNumFour<T>
where
    T: Mul<Output = T> + Copy + Clone + Default + Display,
{
    fn multiply(&self) -> T {
        self.number_one * self.number_two
    }
}

impl<T> MyDiv<T> for DblNumFour<T>
where
    T: Div<Output = T> + Copy + Clone + Default + Display,
{
    fn divide(&self) -> T {
        self.number_one / self.number_two
    }
}

// ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

impl<T> DblNumFour<T>
where
    T: Clone + Copy + Default + Display,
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
