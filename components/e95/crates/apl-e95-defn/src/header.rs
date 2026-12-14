//! The header: `Z←L F R;LOCALS`, every part but the name optional;
//! for an operator `Z←L (F OP G) R;LOCALS`, with one operand or two.

use crate::label::{grouped, is_name};

/// A function's header.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header {
    pub result: Option<String>,
    pub left: Option<String>,
    pub name: String,
    pub right: Option<String>,
    /// An operator's operand names, the left one then the right; none
    /// for a function.
    pub operands: Vec<String>,
    pub locals: Vec<String>,
}

impl Header {
    /// The header in `text`, if it is one: semicolons, or blanks after
    /// the first semicolon, separate the locals.
    #[must_use]
    pub fn parse(text: &str) -> Option<Header> {
        let (call, rest) = text.split_once(';').unwrap_or((text, ""));
        let locals = rest
            .split([';', ' '])
            .filter(|s| !s.is_empty())
            .map(String::from);
        let (result, call) = call
            .split_once('←')
            .map_or((None, call), |(z, call)| (Some(z.trim().to_string()), call));
        let (left, name, right, operands) = parts(call)?;
        let header = Header {
            result,
            left,
            name,
            right,
            operands,
            locals: locals.collect(),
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
        let named = if self.operands.is_empty() {
            self.name.clone()
        } else {
            let mut ops = self.operands.clone();
            ops.insert(1, self.name.clone());
            format!("({})", ops.join(" "))
        };
        let call = [
            self.left.as_deref(),
            Some(named.as_str()),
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
    /// arguments', an operator's operands' and the locals.
    #[must_use]
    pub fn local_names(&self) -> Vec<String> {
        let call = [&self.result, &self.left, &self.right]
            .into_iter()
            .flatten();
        call.chain(&self.operands)
            .chain(&self.locals)
            .cloned()
            .collect()
    }
}

/// A header's call: the left argument, the name, the right argument
/// and an operator's operands.
type Parts = (Option<String>, String, Option<String>, Vec<String>);

/// The parts of `call`: an operator's name and operands are in
/// parentheses, and it takes a right argument.
fn parts(call: &str) -> Option<Parts> {
    let (outer, operands) = grouped(call)?;
    let words: Vec<String> = outer.split_whitespace().map(String::from).collect();
    let (left, name, right) = match words.as_slice() {
        [f] => (None, f.clone(), None),
        [f, r] => (None, f.clone(), Some(r.clone())),
        [l, f, r] => (Some(l.clone()), f.clone(), Some(r.clone())),
        _ => return None,
    };
    match (operands.as_slice(), name.as_str(), &right) {
        ([], _, _) => Some((left, name, right, operands)),
        ([f, op] | [f, op, _], "\u{0}", Some(_)) => {
            let ops = [vec![f.clone()], operands[2..].to_vec()].concat();
            Some((left, op.clone(), right, ops))
        }
        _ => None,
    }
}
