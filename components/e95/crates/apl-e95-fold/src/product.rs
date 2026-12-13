//! The outer and inner products.

use apl_e95_axis::{lines, prototype, shaped};
use apl_e95_each::Apply;
use apl_e95_value::{AplResult, Array, Item};

use crate::fold::reduce;

/// `l∘.f r`: `f` on every item of `l` with every item of `r`, in the
/// shape of both.
///
/// # Errors
/// What `f` reports.
pub fn outer(l: &Array, r: &Array, f: &mut Apply) -> AplResult<Array> {
    let mut items = Vec::with_capacity(l.items.len() * r.items.len());
    for x in &l.items {
        for y in &r.items {
            items.push(Item::of(f(0, Some(&x.array()), &y.array())?));
        }
    }
    shaped(
        [l.shape.clone(), r.shape.clone()].concat(),
        items,
        &prototype(l),
    )
}

/// `l f.g r`: for each row along `l`'s last axis and each column along
/// `r`'s first, `f/` of the row `g` the column. Operand 0 is `f`,
/// operand 1 is `g`.
///
/// # Errors
/// What `f` and `g` report.
pub fn inner(l: &Array, r: &Array, fg: &mut Apply, id: Option<&Item>) -> AplResult<Array> {
    let (rows, lead) = cells(l, true);
    let (cols, trail) = cells(r, false);
    let mut items = Vec::with_capacity(rows.len() * cols.len());
    for row in &rows {
        for col in &cols {
            let t = fg(1, Some(row), col)?;
            let s = if t.shape.is_empty() {
                t
            } else {
                reduce(t.shape.len() - 1, &t, &mut |_, a, b| fg(0, a, b), id)?
            };
            items.push(s.items[0].clone());
        }
    }
    shaped([lead, trail].concat(), items, &prototype(l))
}

/// The vectors along an array's last axis (`last`) or its first, and
/// the shape of the other axes; a scalar is its own one cell.
fn cells(a: &Array, last: bool) -> (Vec<Array>, Vec<usize>) {
    if a.shape.is_empty() {
        return (vec![a.clone()], Vec::new());
    }
    let k = if last { a.shape.len() - 1 } else { 0 };
    let mut others = a.shape.clone();
    others.remove(k);
    let cells = lines(a, k).into_iter().map(Array::vector).collect();
    (cells, others)
}
