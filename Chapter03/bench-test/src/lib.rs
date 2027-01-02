#![cfg_attr(feature = "unstable-bench", feature(test))]

#[cfg(feature = "unstable-bench")]
extern crate test;

#[cfg(feature = "unstable-bench")]
use test::Bencher;

pub fn do_nothing_slowly() {
    print!(".");
    for _ in 1..10_000_000 {};
}

pub fn do_nothing_fast() {
}

#[cfg(feature = "unstable-bench")]
#[bench]
fn bench_nothing_slowly(b: &mut Bencher) {
    b.iter(|| do_nothing_slowly());
}

#[cfg(feature = "unstable-bench")]
#[bench]
fn bench_nothing_fast(b: &mut Bencher) {
    b.iter(|| do_nothing_fast());
}

