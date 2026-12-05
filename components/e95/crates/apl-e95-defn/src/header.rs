//! The header: `Z←L F R;LOCALS`, every part but the name optional.

use crate::label::is_name;

/// A function's header.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header {
    pub result: Option<String>,
    pub left: Option<String>,
    pub name: String,
    pub right: Option<String>,
    pub locals: Vec<String>,
}

impl Header {
    /// The header in `text`, if it is one: semicolons, or blanks after
    /// the first semicolon, separate the locals. `None` for an
    /// operator's header, which (E) does not take yet.
    #[must_use]
    pub fn parse(text: &str) -> Option<Header> {
        let mut sections = text.split(';');
        let call = sections.next()?;
        let locals: Vec<String> = sections
            .flat_map(str::split_whitespace)
            .map(String::from)
            .collect();
        let (result, call) = call
            .split_once('←')
            .map_or((None, call), |(z, call)| (Some(z.trim().to_string()), call));
        let (left, name, right) = parts(call)?;
        let header = Header {
            result,
            left,
            name,
            right,
            locals,
        };
        let valid = header
            .local_names()
            .iter()
            .chain([&header.name])
            .all(|n| is_name(n) || (n.starts_with('⎕') && n.len() > 3));
        valid.then_some(header)
    }

    /// The header as it is shown: `Z←L F R;A;B`.
    #[must_use]
    pub fn text(&self) -> String {
        let mut text = String::new();
        if let Some(z) = &self.result {
            text.push_str(z);
            text.push('←');
        }
        let call = [
            self.left.as_deref(),
            Some(self.name.as_str()),
            self.right.as_deref(),
        ];
        text.push_str(&call.into_iter().flatten().collect::<Vec<_>>().join(" "));
        for local in &self.locals {
            text.push(';');
            text.push_str(local);
        }
        text
    }

    /// The names the header makes local: the result's, the
    /// arguments' and the locals.
    #[must_use]
    pub fn local_names(&self) -> Vec<String> {
        let call = [&self.result, &self.left, &self.right]
            .into_iter()
            .flatten();
        call.chain(&self.locals).cloned().collect()
    }
}

/// The left argument, the name and the right argument in `call`.
fn parts(call: &str) -> Option<(Option<String>, String, Option<String>)> {
    let words: Vec<String> = call.split_whitespace().map(String::from).collect();
    match words.as_slice() {
        [f] => Some((None, f.clone(), None)),
        [f, r] => Some((None, f.clone(), Some(r.clone()))),
        [l, f, r] => Some((Some(l.clone()), f.clone(), Some(r.clone()))),
        _ => None,
    }
}
