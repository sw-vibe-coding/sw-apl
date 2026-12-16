//! Add, subtract, multiply and divide.

use std::ops::{Add, Div, Mul, Sub};

use crate::Complex;

impl Add for Complex {
    type Output = Complex;
    fn add(self, z: Complex) -> Complex {
        Complex::new(self.re + z.re, self.im + z.im)
    }
}

impl Sub for Complex {
    type Output = Complex;
    fn sub(self, z: Complex) -> Complex {
        Complex::new(self.re - z.re, self.im - z.im)
    }
}

impl Mul for Complex {
    type Output = Complex;
    fn mul(self, z: Complex) -> Complex {
        Complex::new(
            self.re * z.re - self.im * z.im,
            self.re * z.im + self.im * z.re,
        )
    }
}

impl Div for Complex {
    type Output = Complex;
    /// Scaled by the divisor's larger part, so neither part's square
    /// overflows (Smith's method).
    fn div(self, z: Complex) -> Complex {
        if z.re.abs() >= z.im.abs() {
            let r = z.im / z.re;
            let d = z.re + z.im * r;
            Complex::new((self.re + self.im * r) / d, (self.im - self.re * r) / d)
        } else {
            let r = z.re / z.im;
            let d = z.re * r + z.im;
            Complex::new((self.re * r + self.im) / d, (self.im * r - self.re) / d)
        }
    }
}
