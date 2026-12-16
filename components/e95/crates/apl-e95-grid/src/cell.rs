//! One item as text.

use apl_display::{Precision, format_number};
use apl_e95_value::{Complex, Item, Number};

/// The text of a simple item, and whether it is a number.
#[must_use]
pub fn cell(item: &Item, pp: usize) -> (String, bool) {
    match item {
        Item::Num(n) => (format_number(*n, Precision::from(pp)), true),
        Item::Cplx(z) => (complex(*z, pp), true),
        Item::Char(c) => (c.to_string(), false),
        Item::Nest(_) => (String::new(), false),
    }
}

/// A nonreal number in J notation, each part as a real number is
/// shown. A part smaller than the other by more than `pp` orders of
/// magnitude is not shown: the real part is then 0, and without an
/// imaginary part the number is shown as real.
fn complex(z: Complex, pp: usize) -> String {
    let part = |x: f64| format_number(Number::from_f64(x + 0.0), Precision::from(pp));
    let small =
        |a: f64, b: f64| a.abs() * 10f64.powi(i32::try_from(pp).unwrap_or(i32::MAX)) < b.abs();
    if small(z.im, z.re) {
        return part(z.re);
    }
    let re = if small(z.re, z.im) { 0.0 } else { z.re };
    format!("{}J{}", part(re), part(z.im))
}

/// A simple vector's line: a blank on either side of a number, none
/// between characters.
#[must_use]
pub fn line(items: &[Item], pp: usize) -> String {
    let mut text = String::new();
    let mut last_number = false;
    for (k, item) in items.iter().enumerate() {
        let (t, number) = cell(item, pp);
        if k > 0 && (number || last_number) {
            text.push(' ');
        }
        text.push_str(&t);
        last_number = number;
    }
    text
}
