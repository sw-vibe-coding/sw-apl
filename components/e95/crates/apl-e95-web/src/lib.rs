//! (E) '95 in a browser: the page sends a line and gets back what the
//! session shows, as text, and the graphics, when a request shows them,
//! as a line of JSON. What it asks of the WebAssembly is here,
//! plain Rust and tested natively; only the exports are wasm's.

mod picture;
mod screen;

pub use picture::json;
pub use screen::{OFF, PICTURE, reply};

#[cfg(target_arch = "wasm32")]
mod wasm;
