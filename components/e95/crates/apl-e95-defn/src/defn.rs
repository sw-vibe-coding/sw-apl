//! A function: its header, its lines and when it was fixed.

use crate::{Header, label};

/// A defined function. `lines[0]` is line 1 of the body, as written,
/// labels and comments kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Defn {
    pub header: Header,
    pub lines: Vec<String>,
    /// When it was fixed, as the line editor shows it.
    pub stamp: String,
}

impl Defn {
    /// The function whose header is `text[0]` and whose body the rest,
    /// fixed at `stamp`; or the row at fault.
    ///
    /// # Errors
    /// Row 0 when the header is not one.
    pub fn fix(text: &[String], stamp: &str) -> Result<Defn, usize> {
        let header = text.first().and_then(|h| Header::parse(h)).ok_or(0usize)?;
        let lines = text[1..].iter().map(|l| l.trim().to_string()).collect();
        Ok(Defn {
            header,
            lines,
            stamp: stamp.to_string(),
        })
    }

    /// The character representation: the header, then the lines.
    #[must_use]
    pub fn cr(&self) -> Vec<String> {
        std::iter::once(self.header.text())
            .chain(self.lines.iter().cloned())
            .collect()
    }

    /// Line `n`'s statements, without its label.
    #[must_use]
    pub fn statement(&self, n: usize) -> &str {
        label(&self.lines[n - 1]).1
    }

    /// The labels and their lines; of two with one name, the last.
    #[must_use]
    pub fn labels(&self) -> Vec<(String, usize)> {
        let mut found: Vec<(String, usize)> = Vec::new();
        for (k, line) in self.lines.iter().enumerate() {
            if let (Some(name), _) = label(line) {
                found.retain(|(n, _)| n != name);
                found.push((name.to_string(), k + 1));
            }
        }
        found
    }
}
