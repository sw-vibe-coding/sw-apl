//! The calls that draw: lines, characters and areas.

use apl_e95_value::Number;

use crate::{Fault, Gddm, Mark, Point};

impl Gddm {
    /// GSMOVE, GSLINE, GSPLNE, GSCHAR, GSAREA, GSENDA and GSCLR.
    pub(crate) fn draw(&mut self, name: &str, nums: &[Number], text: &str) -> Result<(), Fault> {
        match name {
            "GSMOVE" => self.moved(self.point(nums[0], nums[1])),
            "GSLINE" => self.lines(vec![self.point(nums[0], nums[1])]),
            "GSPLNE" => {
                let n = (nums.len() - 1) / 2;
                let (xs, ys) = (&nums[1..=n], &nums[n + 1..]);
                let points = xs.iter().zip(ys).map(|(x, y)| self.point(*x, *y));
                self.lines(points.collect());
            }
            "GSCHAR" => self.picture.marks.push(Mark::Text {
                at: self.point(nums[0], nums[1]),
                text: text.to_string(),
                color: self.color,
            }),
            "GSAREA" => self.area = Some(vec![self.at]),
            "GSENDA" => self.picture.marks.push(Mark::Area {
                points: self.area.take().unwrap_or_default(),
                color: self.color,
            }),
            "GSCLR" => self.picture.marks.clear(),
            _ => return Err((8, 0)),
        }
        Ok(())
    }

    /// The window's point `(x, y)` on the field.
    fn point(&self, x: Number, y: Number) -> Point {
        let (x, y) = (x.as_f64(), y.as_f64());
        let [x1, x2, y1, y2] = self.window;
        ((x - x1) / (x2 - x1), (y - y1) / (y2 - y1))
    }

    /// Move the pen; in an area, start its outline there.
    fn moved(&mut self, to: Point) {
        self.at = to;
        if let Some(area) = &mut self.area {
            area.clear();
            area.push(to);
        }
    }

    /// Lines from the pen through `points`, or the area's outline.
    fn lines(&mut self, points: Vec<Point>) {
        let Some(&last) = points.last() else { return };
        if let Some(area) = &mut self.area {
            area.extend(points);
        } else {
            let mut all = vec![self.at];
            all.extend(points);
            let (color, style, width) = (self.color, self.style, self.width);
            self.picture.marks.push(Mark::Line {
                points: all,
                color,
                style,
                width,
            });
        }
        self.at = last;
    }
}
