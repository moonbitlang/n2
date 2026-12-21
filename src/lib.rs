#![allow(clippy::all)]
pub mod canon;
pub mod db;
pub mod densemap;
mod depfile;
mod eval;
pub mod graph;
mod hash;
pub mod load;
mod output;
pub mod parse;
mod process;
#[cfg(all(unix, not(target_os = "emscripten")))]
mod process_posix;
#[cfg(windows)]
mod process_win;
pub mod progress;
pub mod run;
pub mod scanner;
mod signal;
pub mod smallmap;
mod task;
pub mod terminal;
pub mod trace;
pub mod work;

// Single-threaded builds always run here. With pthreads, joining a worker
// here can deadlock when that worker proxies terminal I/O to the runtime.
#[cfg(target_os = "emscripten")]
fn on_emscripten_runtime_thread() -> bool {
    extern "C" {
        fn emscripten_is_main_runtime_thread() -> libc::c_int;
    }
    // SAFETY: This Emscripten query has no preconditions.
    unsafe { emscripten_is_main_runtime_thread() != 0 }
}

#[cfg(feature = "jemalloc")]
#[cfg(not(any(windows, target_arch = "wasm32")))]
use jemallocator::Jemalloc;

#[cfg(feature = "jemalloc")]
#[cfg(not(any(windows, target_arch = "wasm32")))]
#[global_allocator]
static GLOBAL: Jemalloc = Jemalloc;
