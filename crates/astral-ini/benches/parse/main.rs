//! Interleaved parser timings with raw samples as JSON lines.

mod case;
mod timing;

cfg_select! {
    all(
        feature = "benchmark-jemalloc",
        target_os = "linux",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ) => {
        use tikv_jemallocator::Jemalloc;

        #[global_allocator]
        static ALLOCATOR: Jemalloc = Jemalloc;
        const ALLOCATOR_NAME: &str = "jemalloc";
    }
    _ => {
        const ALLOCATOR_NAME: &str = "system";
    }
}

fn main() {
    timing::run(ALLOCATOR_NAME);
}
