use apl_e95_complex::Complex;
use apl_e95_cround::{binomial, ceiling, factorial, floor, residue};

fn c(re: f64, im: f64) -> Complex {
    Complex::new(re, im)
}

#[test]
fn floor_on_the_edges_of_its_rectangle() {
    assert_eq!(floor(c(0.5, 0.5), 0.0), c(1.0, 0.0));
    assert_eq!(floor(c(0.4, 0.5), 0.0), c(0.0, 0.0));
    assert_eq!(floor(c(0.4, 0.7), 0.0), c(0.0, 1.0));
    assert_eq!(floor(c(-0.5, 0.0), 0.0), c(-1.0, 0.0));
    assert_eq!(ceiling(c(0.5, 0.5), 0.0), c(0.0, 1.0));
}

#[test]
fn residue_by_zero_is_the_argument() {
    assert_eq!(residue(c(0.0, 0.0), c(3.0, 4.0)), c(3.0, 4.0));
    assert_eq!(residue(c(3.0, 4.0), c(7.0, 10.0)), c(1.0, 2.0));
}

#[test]
fn gamma_agrees_with_whole_factorials_and_refuses_poles() {
    let near = |z: Complex, w: Complex| (z - w).abs() < 1e-12 * w.abs().max(1.0);
    assert!(near(factorial(c(4.0, 0.0)).expect("4"), c(24.0, 0.0)));
    assert!(near(
        factorial(c(-0.5, 0.0)).expect("-0.5"),
        c(std::f64::consts::PI.sqrt(), 0.0)
    ));
    assert!(factorial(c(-2.0, 0.0)).is_none());
    assert!(near(
        binomial(c(2.0, 0.0), c(5.0, 0.0)).expect("2!5"),
        c(10.0, 0.0)
    ));
    assert_eq!(binomial(c(3.0, 0.0), c(2.0, 0.0)), Some(c(0.0, 0.0)));
}
