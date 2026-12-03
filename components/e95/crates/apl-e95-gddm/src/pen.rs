//! The state GDDM keeps between calls, and the calls that set it.

use apl_e95_value::Number;

use crate::table::level;
use crate::{Picture, Point};

/// A GDDM error: its severity (4, 8, 12 or 16) and its return code.
/// (E) gives severity 8 and code 0 for a value a call cannot take.
pub type Fault = (i64, i64);

/// GDDM for one program: the picture, the pen, the window onto the
/// field, and the picture last shown, for the screen to draw.
#[derive(Clone, Debug, PartialEq)]
pub struct Gddm {
    pub picture: Picture,
    pub shown: Option<Picture>,
    pub(crate) color: i64,
    pub(crate) style: i64,
    pub(crate) width: i64,
    pub(crate) window: [f64; 4],
    pub(crate) at: Point,
    pub(crate) area: Option<Vec<Point>>,
}

impl Default for Gddm {
    /// The whole screen as the field, a window of 0 to 100 each way,
    /// the default color, line style and width, the pen at the origin.
    fn default() -> Self {
        Gddm {
            picture: Picture {
                field: [1, 1, 32, 80],
                marks: Vec::new(),
            },
            shown: None,
            color: 0,
            style: 0,
            width: 1,
            window: [0.0, 100.0, 0.0, 100.0],
            at: (0.0, 0.0),
            area: None,
        }
    }
}

impl Gddm {
    /// Make the call `name` with its numbers and characters, giving its
    /// numeric results.
    ///
    /// # Errors
    /// A GDDM error for a value the call cannot take.
    pub fn call(&mut self, name: &str, nums: &[Number], text: &str) -> Result<Vec<f64>, Fault> {
        let first = nums.first().copied().unwrap_or(Number::Int(0));
        match name {
            "GSCOL" => self.color = level(first, -2, 8)?,
            "GSLT" => self.style = level(first, 0, 8)?,
            "GSLW" => self.width = level(first, 0, 2)?,
            "GSFLD" => self.field(nums)?,
            "GSWIN" => self.window(nums)?,
            "GSSEG" | "GSSCLS" => {}
            "ASREAD" | "FSFRCE" => {
                self.shown = Some(self.picture.clone());
                return Ok(if name == "ASREAD" {
                    vec![0.0; 3]
                } else {
                    Vec::new()
                });
            }
            _ => self.draw(name, nums, text)?,
        }
        Ok(Vec::new())
    }

    /// GSFLD: the field's first row and column, depth and width, on the
    /// 3279's 32 rows of 80.
    fn field(&mut self, nums: &[Number]) -> Result<(), Fault> {
        let [row, col, depth, width] = [0, 1, 2, 3].map(|k| level(nums[k], 1, 80));
        let [row, col, depth, width] = [row?, col?, depth?, width?];
        if row + depth > 33 || col + width > 81 {
            return Err((8, 0));
        }
        self.picture.field =
            [row, col, depth, width].map(|n| n.unsigned_abs().try_into().unwrap_or(0));
        Ok(())
    }

    /// GSWIN: the window's left, right, bottom and top, each pair apart.
    fn window(&mut self, nums: &[Number]) -> Result<(), Fault> {
        let w = [0, 1, 2, 3].map(|k| nums[k].as_f64());
        if (w[1] - w[0]).abs() < f64::MIN_POSITIVE || (w[3] - w[2]).abs() < f64::MIN_POSITIVE {
            return Err((8, 0));
        }
        self.window = w;
        Ok(())
    }
}
