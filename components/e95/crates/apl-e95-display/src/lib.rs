//! (E) '95's default display, as the APL2 Language Reference gives it
//! (chapter 2, "Display of Arrays"; docs/mode-e.md, "Display"). A
//! simple vector is one line, numbers set off by a blank and
//! characters run together. A simple matrix's columns are each
//! formatted on their own, decimal points aligned, and a column with
//! a number in it set off by a blank. Planes are separated by a blank
//! line, and by one more for each axis above three.

mod block;
mod layout;
mod nested;

pub use layout::display;
