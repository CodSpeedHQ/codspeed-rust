use codspeed::codspeed::black_box;
use codspeed_bencher_compat::{benchmark_group, benchmark_main, Bencher};

pub fn sum_range(bench: &mut Bencher) {
    bench.iter(|| (0..100).fold(0, |x, y| black_box(x + y)))
}

pub fn alloc_vec(bench: &mut Bencher) {
    const N: usize = 1024;
    bench.iter(|| vec![0u8; N]);

    bench.bytes = N as u64;
}

mod nested {
    use super::*;

    pub fn sum_range(bench: &mut Bencher) {
        bench.iter(|| (0..100).fold(0, |x, y| black_box(x + y)))
    }

    pub fn alloc_vec(bench: &mut Bencher) {
        const N: usize = 1024;
        bench.iter(|| vec![0u8; N]);

        bench.bytes = N as u64;
    }
}

benchmark_group!(
    benches,
    sum_range,
    alloc_vec,
    nested::sum_range,
    nested::alloc_vec
);
benchmark_main!(benches);
