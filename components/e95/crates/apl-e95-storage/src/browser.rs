//! Library 1 in a page, in the browser's storage.

use apl_e95_library::Store;

use crate::local::{names, put, read};

/// Library 1 in a page: the browser's local storage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Browser;

impl Store for Browser {
    fn names(&self) -> Vec<String> {
        names()
    }

    fn read(&self, name: &str) -> Option<String> {
        read(name)
    }

    fn write(&mut self, name: &str, text: &str) -> Result<(), String> {
        if put(name, Some(text)) {
            Ok(())
        } else {
            Err("LIBRARY I/O ERROR".to_string())
        }
    }

    fn remove(&mut self, name: &str) -> bool {
        put(name, None)
    }
}
