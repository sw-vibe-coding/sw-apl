//! Negative, conjugate, magnitude and angle.

use std::ops::Neg;

use crate::Complex;

impl Neg for Complex {
    type Output = Complex;
    fn neg(self) -> Complex {
        Complex::new(-self.re, -self.im)
    }
}

impl Complex {
    /// `+Z`: the imaginary part's sign changed.
    #[must_use]
    pub fn conj(self) -> Complex {
        Complex::new(self.re, -self.im)
    }

    /// `|Z`, the distance from 0.
    #[must_use]
    pub fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }

    /// `12○Z`, the angle from the positive real axis, in `(-π, π]`.
    #[must_use]
    pub fn arg(self) -> f64 {
        self.im.atan2(self.re)
    }
}
