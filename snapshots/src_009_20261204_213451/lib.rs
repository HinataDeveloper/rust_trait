// lib.rs
// Date: Thu Dec 03 2026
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

use std::fmt::Display;

pub trait Name {
    fn show_name(&self) -> &str;
}

pub trait Family {
    fn show_family(&self) -> &str;
}

pub trait FullName: Name + Family {
    fn full_name(&self) -> String;
}

#[derive(Debug, Default)]
pub struct Person {
    id: u64,
    first_name: String,
    last_name: String,
    age: u32,
}

impl Name for Person {
    fn show_name(&self) -> &str {
        &self.first_name
    }
}

impl Family for Person {
    fn show_family(&self) -> &str {
        &self.last_name
    }
}

impl FullName for Person {
    fn full_name(&self) -> String {
        format!("name:{} family:{}", self.show_name(), self.show_family())
    }
}

/*
impl Default for Person {
    fn default() -> Self {
        Self {
            id: u64::default(),
            first_name: String::new(),
            last_name: String::new(),
            age: u32::default(),
        }
    }
}
*/

impl Display for Person {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "[ first_name:{}, last_name:{}, age:{} ]",
            self.first_name, self.last_name, self.age
        )
    }
}

impl Person {
    #[must_use]
    pub fn new() -> Self {
        Self {
            id: u64::default(),
            first_name: String::new(),
            last_name: String::new(),
            age: u32::default(),
        }
    }

    #[must_use]
    pub fn new_from(
        id: u64,
        first_name: impl Into<String>,
        last_name: impl Into<String>,
        age: u32,
    ) -> Self {
        Self {
            id,
            first_name: first_name.into(),
            last_name: last_name.into(),
            age,
        }
    }

    pub const fn set_person_id(&mut self, id: u64) {
        self.id = id;
    }

    pub fn set_first_name(&mut self, first_name: impl Into<String>) {
        self.first_name = first_name.into();
    }

    pub fn set_last_name(&mut self, last_name: impl Into<String>) {
        self.last_name = last_name.into();
    }

    pub const fn set_age(&mut self, age: u32) {
        self.age = age;
    }

    #[must_use]
    pub const fn person_id(&self) -> u64 {
        self.id
    }

    #[must_use]
    pub fn first_name(&self) -> &str {
        &self.first_name
    }

    #[must_use]
    pub fn last_name(&self) -> &str {
        &self.last_name
    }

    #[must_use]
    pub const fn age(&self) -> u32 {
        self.age
    }
}
