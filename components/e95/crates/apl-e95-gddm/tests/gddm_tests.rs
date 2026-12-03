//! The GDDM calls (E) provides: their codes and parameters, and the
//! picture they draw on the 3279's graphics field.

use apl_e95_gddm::{Gddm, Mark, Param, by_code, by_name};
use apl_e95_value::Number;

fn n(xs: &[f64]) -> Vec<Number> {
    xs.iter().map(|&x| Number::from_f64(x)).collect()
}

fn call(g: &mut Gddm, name: &str, nums: &[f64]) -> Vec<f64> {
    g.call(name, &n(nums), "").expect(name)
}

#[test]
fn ibms_documented_codes_are_kept() {
    // The System Services Reference and Using the Supplied Routines
    // give these; (E)'s others are its own (docs/mode-e.md).
    assert_eq!(by_name("ASREAD").map(|c| c.code), Some(101));
    assert_eq!(by_name("GSCOL").map(|c| c.code), Some(514));
    assert_eq!(by_code(514).map(|c| c.name), Some("GSCOL"));
    assert!(by_code(0).is_none());
}

#[test]
fn a_calls_parameters_say_how_to_split_a_request() {
    let plne = by_name("GSPLNE").unwrap();
    assert_eq!(plne.ins, [Param::Len, Param::Arr, Param::Arr]);
    let chars = by_name("GSCHAR").unwrap();
    assert_eq!(
        chars.ins,
        [Param::Num, Param::Num, Param::Len, Param::Chars]
    );
    assert_eq!(by_name("ASREAD").unwrap().outs, 3);
}

#[test]
fn a_line_is_drawn_in_the_windows_coordinates_with_the_pen() {
    let mut g = Gddm::default();
    call(&mut g, "GSCOL", &[2.0]);
    call(&mut g, "GSLT", &[3.0]);
    call(&mut g, "GSMOVE", &[0.0, 0.0]);
    call(&mut g, "GSLINE", &[50.0, 100.0]);
    let Mark::Line {
        points,
        color,
        style,
        width,
    } = &g.picture.marks[0]
    else {
        panic!("{:?}", g.picture.marks)
    };
    assert_eq!(points, &[(0.0, 0.0), (0.5, 1.0)]);
    assert_eq!((*color, *style, *width), (2, 3, 1));
}

#[test]
fn the_window_and_the_field_can_be_set() {
    let mut g = Gddm::default();
    assert_eq!(g.picture.field, [1, 1, 32, 80], "the 3279's whole screen");
    call(&mut g, "GSFLD", &[1.0, 1.0, 5.0, 7.0]);
    call(&mut g, "GSWIN", &[0.0, 10.0, 0.0, 20.0]);
    call(&mut g, "GSMOVE", &[5.0, 5.0]);
    call(&mut g, "GSPLNE", &[2.0, 10.0, 0.0, 20.0, 0.0]);
    assert_eq!(g.picture.field, [1, 1, 5, 7]);
    let Mark::Line { points, .. } = &g.picture.marks[0] else {
        panic!()
    };
    assert_eq!(points, &[(0.5, 0.25), (1.0, 1.0), (0.0, 0.0)]);
}

#[test]
fn characters_and_areas() {
    let mut g = Gddm::default();
    g.call("GSCHAR", &n(&[10.0, 20.0, 5.0]), "SALES").unwrap();
    call(&mut g, "GSAREA", &[0.0]);
    call(&mut g, "GSMOVE", &[0.0, 0.0]);
    call(&mut g, "GSPLNE", &[2.0, 100.0, 100.0, 0.0, 100.0]);
    call(&mut g, "GSENDA", &[]);
    assert_eq!(
        g.picture.marks[0],
        Mark::Text {
            at: (0.1, 0.2),
            text: "SALES".into(),
            color: 0
        }
    );
    let Mark::Area { points, .. } = &g.picture.marks[1] else {
        panic!()
    };
    assert_eq!(points.len(), 3);
}

#[test]
fn asread_shows_the_picture_and_answers_enter() {
    let mut g = Gddm::default();
    call(&mut g, "GSLINE", &[10.0, 10.0]);
    assert!(g.shown.is_none());
    assert_eq!(call(&mut g, "ASREAD", &[]), [0.0, 0.0, 0.0]);
    assert_eq!(g.shown.take().map(|p| p.marks.len()), Some(1));
    call(&mut g, "GSCLR", &[]);
    assert!(g.picture.marks.is_empty());
}

#[test]
fn a_value_gddm_cannot_take_is_its_error() {
    let mut g = Gddm::default();
    assert_eq!(g.call("GSCOL", &n(&[99.0]), ""), Err((8, 0)));
    assert_eq!(g.call("GSCOL", &n(&[2.5]), ""), Err((8, 0)));
    assert_eq!(g.call("GSWIN", &n(&[1.0, 1.0, 0.0, 1.0]), ""), Err((8, 0)));
}
