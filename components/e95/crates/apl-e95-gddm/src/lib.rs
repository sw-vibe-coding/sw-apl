//! The GDDM calls (E) provides through auxiliary processor 126, and the
//! picture they draw on the 3279's graphics field (docs/mode-e.md,
//! "Shared variables and auxiliary processor 126"). IBM's manuals give
//! a few calls' codes; the rest are (E)'s own, and so is what a call
//! does where only GDDM's own reference, not available, would say.

mod draw;
mod pen;
mod table;

pub use pen::{Fault, Gddm};
pub use table::{CALLS, Call, Param, by_code, by_name};

/// A point on the graphics field: 0 to 1 across from the left and 0 to
/// 1 up from the bottom.
pub type Point = (f64, f64);

/// What the graphics field shows: where it is on the screen, as its
/// first row and column, depth and width, and what is drawn on it.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub field: [usize; 4],
    pub marks: Vec<Mark>,
}

/// One thing drawn. Colors are GDDM's numbers: 0 the default, 1 blue,
/// 2 red, 3 pink, 4 green, 5 turquoise, 6 yellow, 7 neutral (white), 8
/// the background. Line styles are 1 to 8 (0 the default, 7 solid, 8
/// invisible); widths 1 and 2.
#[derive(Clone, Debug, PartialEq)]
pub enum Mark {
    Line {
        points: Vec<Point>,
        color: i64,
        style: i64,
        width: i64,
    },
    Text {
        at: Point,
        text: String,
        color: i64,
    },
    Area {
        points: Vec<Point>,
        color: i64,
    },
}
