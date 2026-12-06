//! The browser's local storage, under the page's own prefix. Storage
//! may be refused (a private window, a full quota): then the library is
//! empty and a save fails.

use web_sys::Storage;

/// The prefix of each workspace's key.
const PREFIX: &str = "sw-apl2-ws:";

/// The page's local storage, if the browser grants it.
fn storage() -> Option<Storage> {
    web_sys::window()?.local_storage().ok()?
}

/// The workspaces' names, sorted.
pub fn names() -> Vec<String> {
    let Some(s) = storage() else {
        return Vec::new();
    };
    let count = s.length().unwrap_or(0);
    let mut names: Vec<String> = (0..count)
        .filter_map(|i| s.key(i).ok().flatten())
        .filter_map(|k| k.strip_prefix(PREFIX).map(String::from))
        .collect();
    names.sort();
    names
}

/// The workspace `name`'s text, if there is one.
pub fn read(name: &str) -> Option<String> {
    storage()?.get_item(&format!("{PREFIX}{name}")).ok()?
}

/// Keep `text` as `name`, or remove `name` when `text` is `None`:
/// whether it was done (for a removal, whether there was one).
pub fn put(name: &str, text: Option<&str>) -> bool {
    let (Some(s), key) = (storage(), format!("{PREFIX}{name}")) else {
        return false;
    };
    match text {
        Some(text) => s.set_item(&key, text).is_ok(),
        None => s.get_item(&key).ok().flatten().is_some() && s.remove_item(&key).is_ok(),
    }
}
