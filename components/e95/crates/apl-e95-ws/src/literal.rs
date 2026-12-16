//! An array as an APL2 expression whose value is that array.

use apl_e95_value::{Array, Item, Number};

/// `a` as APL2 that gives it back: a number or a quoted character for a
/// simple scalar, `⊂` and its item for an enclosed one; a vector as
/// its items side by side, a quoted string when they are characters;
/// any other shape as the shape, `⍴` and the items.
#[must_use]
pub fn literal(a: &Array) -> String {
    match a.shape.as_slice() {
        [] => scalar(&a.items[0]),
        [n] if *n != 1 => items(a),
        shape => {
            let shape: Vec<String> = shape.iter().map(ToString::to_string).collect();
            format!("{}⍴{}", shape.join(" "), items(a))
        }
    }
}

/// The items side by side: `,x` for one, a string when all are
/// characters, and for none what has the prototype: `''`, `⍳0`, or
/// `0⍴` an enclosed array.
fn items(a: &Array) -> String {
    let items = a.items.as_slice();
    let chars: Option<String> = items
        .iter()
        .map(|i| match i {
            Item::Char(c) => Some(*c),
            _ => None,
        })
        .collect();
    match (items, chars) {
        ([], _) => match a.proto.as_deref() {
            Some(Item::Char(_)) => "''".to_string(),
            Some(nested @ Item::Nest(_)) => format!("0⍴{}", scalar(nested)),
            _ => "⍳0".to_string(),
        },
        ([one], _) => format!(",{}", scalar(one)),
        (_, Some(text)) => format!("'{}'", text.replace('\'', "''")),
        _ => items.iter().map(atom).collect::<Vec<_>>().join(" "),
    }
}

/// One item standing alone as a scalar: enclosed, if it is nested.
fn scalar(item: &Item) -> String {
    match item {
        Item::Nest(inner) => format!("⊂({})", literal(inner)),
        simple => atom(simple),
    }
}

/// One item among others: a number, a quoted character, or a nested array in
/// parentheses.
fn atom(item: &Item) -> String {
    match item {
        Item::Num(Number::Int(k)) => k.to_string().replace('-', "¯"),
        Item::Num(Number::Float(x)) => format!("{x:?}").replace('-', "¯").replace('e', "E"),
        Item::Cplx(z) => format!("{:?}J{:?}", z.re, z.im)
            .replace('-', "¯")
            .replace('e', "E"),
        Item::Char(c) => format!(
            "'{}'",
            if *c == '\'' {
                "''".to_string()
            } else {
                c.to_string()
            }
        ),
        Item::Nest(a) => format!("({})", literal(a)),
    }
}
