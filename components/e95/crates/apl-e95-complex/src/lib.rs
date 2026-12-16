//! (E) '95's complex numbers (docs/mode-e.md, "Values"): a real and an
//! imaginary part, the arithmetic on them, and the powers and
//! logarithms that take a real number out of the reals. APL2 holds
//! every number as complex; (E) holds one this way only when its
//! imaginary part is not 0.

mod arith;
mod parts;
mod power;

/// A complex number.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Complex {
    pub re: f64,
    pub im: f64,
}

impl Complex {
    /// `0J1`, the square root of `¯1`.
    pub const I: Complex = Complex { re: 0.0, im: 1.0 };

    /// `re J im`.
    #[must_use]
    pub const fn new(re: f64, im: f64) -> Complex {
        Complex { re, im }
    }

    /// Whether `self` and `z` are equal within comparison tolerance
    /// `ct`: their distance no more than `ct` times the larger
    /// magnitude.
    #[must_use]
    pub fn near(self, z: Complex, ct: f64) -> bool {
        self == z || (self - z).abs() <= ct * self.abs().max(z.abs())
    }

    /// The number of magnitude `m` at angle `d` in degrees, `mDd`: a
    /// whole number of quarter turns exactly.
    #[must_use]
    pub fn degrees(m: f64, d: f64) -> Complex {
        let quarters = d / 90.0;
        if quarters.fract() != 0.0 {
            return Complex::polar(m, d.to_radians());
        }
        let q = quarters.rem_euclid(4.0);
        if q < 0.5 {
            Complex::new(m, 0.0)
        } else if q < 1.5 {
            Complex::new(0.0, m)
        } else if q < 2.5 {
            Complex::new(-m, 0.0)
        } else {
            Complex::new(0.0, -m)
        }
    }

    /// The number of magnitude `m` at angle `a` in radians, `mRa`. An
    /// angle that is a whole number of half turns gives a real number,
    /// as APL2 says it does, not one a rounding away from it.
    #[must_use]
    pub fn polar(m: f64, a: f64) -> Complex {
        let turns = a / std::f64::consts::PI;
        if turns.fract() == 0.0 {
            let sign = if turns.rem_euclid(2.0) == 0.0 {
                1.0
            } else {
                -1.0
            };
            return Complex::new(sign * m, 0.0);
        }
        Complex::new(m * a.cos(), m * a.sin())
    }
}
