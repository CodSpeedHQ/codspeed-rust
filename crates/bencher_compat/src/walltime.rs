use codspeed::utils::{caller_file_path, get_formated_function_path};

pub use bencher::black_box;
#[doc(hidden)]
pub use criterion::Criterion;

pub struct Bencher<'a, 'b> {
    /// Retained for compatibility; CodSpeed reports time per iteration, not throughput.
    pub bytes: u64,
    inner: &'b mut criterion::Bencher<'a>,
}

impl Bencher<'_, '_> {
    pub fn iter<T>(&mut self, inner: impl FnMut() -> T) {
        self.inner.iter(inner);
    }
}

#[doc(hidden)]
#[track_caller]
pub fn run_benchmark(criterion: &mut Criterion, name: &str, benchmark: fn(&mut Bencher)) {
    criterion.set_current_file(caller_file_path());
    criterion.bench_function(&get_formated_function_path(name), |inner| {
        benchmark(&mut Bencher { bytes: 0, inner });
    });
}

#[macro_export]
macro_rules! benchmark_group {
    ($group_name:ident, $($function:path),+ $(,)?) => {
        pub fn $group_name(criterion: &mut $crate::Criterion) {
            $($crate::run_benchmark(criterion, ::std::stringify!($function), $function);)+
        }
    };
}

#[macro_export]
macro_rules! benchmark_main {
    ($($group_name:path),+ $(,)?) => {
        fn main() {
            let mut criterion = $crate::Criterion::default().configure_from_args();
            $($group_name(&mut criterion);)+
            criterion.final_summary();
        }
    };
}
