//! A line typed while a definition is open.

use crate::lines::{ONE, after, key};
use crate::{Editor, Step};

impl Editor {
    /// Take `line`: a command in brackets, with text after it for that
    /// line, or text for the line prompted for; a del at the end closes
    /// the definition. What it showed, and where the definition stands.
    pub fn take(&mut self, line: &str) -> (Vec<String>, Step) {
        let line = line.trim_end();
        let close = line.ends_with('∇') && !line.contains('⍝');
        let line = line.trim_end_matches('∇').trim();
        let (shown, quit) =
            if let Some((command, rest)) = line.strip_prefix('[').and_then(|c| c.split_once(']')) {
                self.command(command.trim(), rest.trim())
            } else {
                if !line.is_empty() {
                    self.lines.insert(self.next, line.to_string());
                    self.next = after(self.next);
                }
                (Vec::new(), false)
            };
        let step = match (quit, close) {
            (true, _) => Step::Quit,
            (false, true) => Step::Close,
            (false, false) => Step::Open,
        };
        (shown, step)
    }

    /// The command in brackets, with `rest`, the text after it.
    fn command(&mut self, command: &str, rest: &str) -> (Vec<String>, bool) {
        if command == "→" {
            return (Vec::new(), true);
        }
        if let Some(list) = command.strip_prefix('∆') {
            for k in list.split_whitespace().filter_map(key) {
                self.lines.remove(&k);
            }
        } else if let Some(spec) = command.strip_prefix('⎕') {
            return (self.display(spec.trim()), false);
        } else if let Some(k) = key(command) {
            self.next = k;
            if !rest.is_empty() {
                self.lines.insert(k, rest.to_string());
                self.next = after(k);
            }
        }
        (Vec::new(), false)
    }

    /// `[⎕]`, the whole definition between dels, the fix time on the
    /// last; `[⎕n m]`, `[⎕n-m]`, `[⎕-m]` or `[⎕n-]`, those lines.
    fn display(&mut self, spec: &str) -> Vec<String> {
        let last = self.last();
        let keys: Vec<u64> = match spec.split_once('-') {
            None if spec.is_empty() => self.lines.keys().copied().collect(),
            None => spec.split_whitespace().filter_map(key).collect(),
            Some((from, to)) => {
                let from = key(from).unwrap_or(0);
                let to = key(to).unwrap_or(last);
                self.lines.range(from..=to).map(|(k, _)| *k).collect()
            }
        };
        let mut shown: Vec<String> = keys.iter().filter_map(|k| self.shown(*k)).collect();
        if spec.is_empty() {
            shown.insert(0, "    ∇".to_string());
            shown.push(format!("    ∇ {}", self.stamp).trim_end().to_string());
            self.next = last + ONE;
        } else if let Some(k) = keys.last() {
            self.next = k + ONE / 10;
        }
        shown
    }

    /// The last line's number.
    pub(crate) fn last(&self) -> u64 {
        self.lines.keys().next_back().copied().unwrap_or(0)
    }
}
