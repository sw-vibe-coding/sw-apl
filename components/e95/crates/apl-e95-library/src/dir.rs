//! A library in a directory: one file a workspace.

use std::fs;
use std::path::PathBuf;

use crate::{SUFFIX, Store};

/// A directory of workspace files, made when one is first saved:
/// `Dir(path)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dir(pub PathBuf);

impl Store for Dir {
    fn names(&self) -> Vec<String> {
        let entries = fs::read_dir(&self.0).into_iter().flatten().flatten();
        let mut names: Vec<String> = entries
            .filter_map(|e| {
                e.file_name()
                    .to_str()?
                    .strip_suffix(SUFFIX)
                    .map(String::from)
            })
            .collect();
        names.sort();
        names
    }

    fn read(&self, name: &str) -> Option<String> {
        fs::read_to_string(self.0.join(format!("{name}{SUFFIX}"))).ok()
    }

    fn write(&mut self, name: &str, text: &str) -> Result<(), String> {
        fs::create_dir_all(&self.0).map_err(|e| e.to_string())?;
        fs::write(self.0.join(format!("{name}{SUFFIX}")), text).map_err(|e| e.to_string())
    }

    fn remove(&mut self, name: &str) -> bool {
        fs::remove_file(self.0.join(format!("{name}{SUFFIX}"))).is_ok()
    }
}
