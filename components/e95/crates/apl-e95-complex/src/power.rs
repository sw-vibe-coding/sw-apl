//! Exponential, logarithm and power.

use crate::Complex;

impl Complex {
    /// `*Z`, e to the power `Z`.
    #[must_use]
    pub fn exp(self) -> Complex {
        let m = self.re.exp();
        Complex::new(m * self.im.cos(), m * self.im.sin())
    }

    /// `⍟Z`, the principal natural logarithm: its imaginary part the
    /// angle, in `(-π, π]`.
    #[must_use]
    pub fn ln(self) -> Complex {
        Complex::new(self.abs().ln(), self.arg())
    }

    /// `L*R`: by repeated multiplication for a whole `R`, exact as
    /// far as the parts are, otherwise `*R×⍟L`, the root with the
    /// smallest angle. `None` for 0 to a power that is not a
    /// nonnegative real number.
    #[must_use]
    pub fn pow(self, r: Complex) -> Option<Complex> {
        if self == Complex::new(0.0, 0.0) {
            return (r.im == 0.0 && r.re >= 0.0)
                .then(|| Complex::new(f64::from(u8::from(r.re == 0.0)), 0.0));
        }
        if r.im == 0.0 && r.re.fract() == 0.0 && r.re.abs() <= 64.0 {
            return Some(self.powi(r.re));
        }
        Some((r * self.ln()).exp())
    }

    /// `L*N` for a whole `N`, by squaring.
    fn powi(self, n: f64) -> Complex {
        let mut z = Complex::new(1.0, 0.0);
        let mut base = self;
        let mut k = n.abs();
        while k > 0.0 {
            if k % 2.0 != 0.0 {
                z = z * base;
            }
            base = base * base;
            k = (k / 2.0).floor();
        }
        if n < 0.0 {
            Complex::new(1.0, 0.0) / z
        } else {
            z
        }
    }
}
