//! A minimal complex number type for the continued fractions and the gamma function.

use std::ops::{Add, Div, Mul, Sub};

/// A complex number re + i·im.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Complex {
    pub re: f64,
    pub im: f64,
}

impl Complex {
    pub const fn new(re: f64, im: f64) -> Self {
        Self { re, im }
    }

    /// |z|, without overflow for large parts.
    pub fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }

    /// Principal natural logarithm.
    pub fn ln(self) -> Self {
        Self::new(self.abs().ln(), self.im.atan2(self.re))
    }
}

impl Add for Complex {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self::new(self.re + o.re, self.im + o.im)
    }
}

impl Sub for Complex {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self::new(self.re - o.re, self.im - o.im)
    }
}

impl Mul for Complex {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        Self::new(
            self.re * o.re - self.im * o.im,
            self.re * o.im + self.im * o.re,
        )
    }
}

impl Div for Complex {
    type Output = Self;
    /// Smith's algorithm, which avoids overflow in |o|².
    fn div(self, o: Self) -> Self {
        if o.re.abs() >= o.im.abs() {
            let r = o.im / o.re;
            let d = o.re + o.im * r;
            Self::new((self.re + self.im * r) / d, (self.im - self.re * r) / d)
        } else {
            let r = o.re / o.im;
            let d = o.re * r + o.im;
            Self::new((self.re * r + self.im) / d, (self.im * r - self.re) / d)
        }
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)] // the sums and products below are exact in binary
mod tests {
    use super::*;

    #[test]
    fn arithmetic() {
        let a = Complex::new(1.0, 2.0);
        let b = Complex::new(3.0, -1.0);
        assert_eq!(a + b, Complex::new(4.0, 1.0));
        assert_eq!(a - b, Complex::new(-2.0, 3.0));
        // (1 + 2i)(3 − i) = 3 − i + 6i + 2 = 5 + 5i.
        assert_eq!(a * b, Complex::new(5.0, 5.0));
        // (5 + 5i)/(3 − i) = 1 + 2i, through both branches of Smith's algorithm.
        let near = |x: Complex, y: Complex| (x - y).abs() < 4.0 * f64::EPSILON;
        assert!(near(Complex::new(5.0, 5.0) / b, a));
        assert!(near(Complex::new(5.0, 5.0) / a, b));
        assert_eq!(Complex::new(3.0, 4.0).abs(), 5.0);
    }

    /// ln(i) = iπ/2 and ln(−e) = 1 + iπ.
    #[test]
    fn logarithm() {
        let l = Complex::new(0.0, 1.0).ln();
        assert_eq!(l.re, 0.0);
        assert!((l.im - std::f64::consts::FRAC_PI_2).abs() < 1.0e-16);
        let l = Complex::new(-std::f64::consts::E, 0.0).ln();
        assert!((l.re - 1.0).abs() < 1.0e-16);
        assert!((l.im - std::f64::consts::PI).abs() < 1.0e-16);
    }
}
