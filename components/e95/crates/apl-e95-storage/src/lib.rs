//! (E) '95's library 1 in a page: the browser's local storage, one
//! entry a workspace. Compiled for WebAssembly alone.

#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(target_arch = "wasm32")]
mod local;

#[cfg(target_arch = "wasm32")]
pub use browser::Browser;
