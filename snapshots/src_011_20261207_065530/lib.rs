// lib.rs
// Date: Mon Dec 07 2026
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

pub trait Show {
    fn obtain_id(&self) -> u64;
    fn obtain_name(&self) -> &str;
    fn obtain_family(&self) -> &str;
    fn obtain_age(&self) -> u32;
    fn details(&self) {
        println!("id:{}", self.obtain_id());
        println!("name:{}", self.obtain_name());
        println!("family:{}", self.obtain_family());
        println!("age:{}", self.obtain_age());
    }
}

#[derive(Debug)]
pub struct Person {
    pub id: u64,
    pub first_name: String,
    pub last_name: String,
    pub age: u32,
}

impl Show for Person {
    fn obtain_id(&self) -> u64 {
        self.id
    }

    fn obtain_name(&self) -> &str {
        &self.first_name
    }

    fn obtain_family(&self) -> &str {
        &self.last_name
    }

    fn obtain_age(&self) -> u32 {
        self.age
    }
}
