//! The items of R as format by specification writes them, before they
//! are placed in their columns.

use apl_e95_value::{AplError, AplResult, ErrorKind, Item, chars};

/// One item written out: a number with the place of its decimal point
/// (the characters before it), or characters.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Cell {
    /// A number's characters and how many come before the point.
    Num(Vec<char>, usize),
    /// A character scalar or vector.
    Text(Vec<char>),
}

/// `item` written to `precision`: decimal places when 0 or more, the
/// digits of scaled form when negative.
///
/// # Errors
/// DOMAIN ERROR for an item that is neither a real number, a
/// character, nor a simple character scalar or vector.
pub(crate) fn cell(item: &Item, precision: i64, fc: &[char; 6]) -> AplResult<Cell> {
    let domain = || AplError::new(ErrorKind::Domain);
    match item {
        Item::Num(n) => Ok(number(n.as_f64(), precision, fc)),
        Item::Char(c) => Ok(Cell::Text(vec![*c])),
        Item::Nest(a) if a.shape.len() < 2 => {
            let text = chars(a).filter(|_| !a.items.is_empty() || is_text(a.proto.as_deref()));
            text.map(Cell::Text).ok_or_else(domain)
        }
        _ => Err(domain()),
    }
}

/// Whether an empty vector's prototype says it is characters.
fn is_text(proto: Option<&Item>) -> bool {
    matches!(proto, Some(Item::Char(_)))
}

/// `x` in decimal form to `precision` places, its whole part left out
/// when it is 0 and there are places, or in scaled form to `-precision`
/// digits with a power of ten as short as it can be. The point is
/// `⎕FC[1]`, the negative sign `⎕FC[6]`; no sign is shown when no
/// digit is left to carry it.
fn number(x: f64, precision: i64, fc: &[char; 6]) -> Cell {
    let places = usize::try_from(precision.unsigned_abs()).unwrap_or(usize::MAX);
    let text = if precision >= 0 {
        let s = format!("{:.places$}", x.abs());
        if places > 0 && s.starts_with("0.") {
            s[1..].to_string()
        } else {
            s
        }
    } else {
        let digits = places.saturating_sub(1);
        format!("{:.digits$e}", x.abs()).replace('e', "E")
    };
    let signed = x < 0.0 && text.chars().any(|c| ('1'..='9').contains(&c));
    let point = text.find(['.', 'E']).unwrap_or(text.len()) + usize::from(signed);
    let sign = signed.then_some(fc[5]);
    let shown = text.chars().map(|c| match c {
        '.' => fc[0],
        '-' => fc[5],
        c => c,
    });
    Cell::Num(sign.into_iter().chain(shown).collect(), point)
}

/// `s` in a field `width` wide, from the left or from the right; one
/// too wide is the field filled with `⎕FC[4]`, or a DOMAIN ERROR when
/// that is 0.
pub(crate) fn place(
    s: &[char],
    width: usize,
    from_left: bool,
    fc: &[char; 6],
) -> AplResult<Vec<char>> {
    let Some(pad) = width.checked_sub(s.len()) else {
        if fc[3] == '0' {
            return Err(AplError::new(ErrorKind::Domain));
        }
        return Ok(vec![fc[3]; width]);
    };
    let blanks = std::iter::repeat_n(' ', pad);
    Ok(if from_left {
        s.iter().copied().chain(blanks).collect()
    } else {
        blanks.chain(s.iter().copied()).collect()
    })
}
