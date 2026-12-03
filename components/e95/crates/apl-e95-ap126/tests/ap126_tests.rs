//! Auxiliary processor 126 as the APL2 System Services Reference (1994)
//! chapter 21 describes it: a request in the control variable, its
//! characters in the data variable, and the return code vector
//! `hrc rc rs nnp lcd np` read back. The figures cited are that
//! chapter's.

use apl_e95_ap126::Ap126;
use apl_e95_value::{Array, Item, Number};

fn ctl(ns: &[i64]) -> Array {
    Array::vector(ns.iter().map(|&n| Item::Num(Number::Int(n))).collect())
}

fn chars(s: &str) -> Array {
    Array::vector(s.chars().map(Item::Char).collect())
}

fn ints(a: &Array) -> Vec<i64> {
    a.items
        .iter()
        .map(|i| match i {
            Item::Num(Number::Int(k)) => *k,
            other => panic!("{other:?}"),
        })
        .collect()
}

fn text(a: &Array) -> String {
    a.items
        .iter()
        .map(|i| match i {
            Item::Char(c) => *c,
            other => panic!("{other:?}"),
        })
        .collect()
}

fn run(ap: &mut Ap126, ns: &[i64], dat: Option<&str>) -> Vec<i64> {
    ints(&ap.request(&ctl(ns), dat.map(chars).as_ref()).0)
}

#[test]
fn asread_answers_as_figure_68_shows() {
    let mut ap = Ap126::default();
    assert_eq!(run(&mut ap, &[101], None), [0, 0, 0, 3, 0, 0, 0, 0]);
    assert!(ap.gddm.shown.is_some(), "the screen shows the picture");
}

#[test]
fn two_requests_answer_as_figure_69_shows() {
    let mut ap = Ap126::default();
    assert_eq!(
        run(&mut ap, &[-7, 4, -9], None),
        [20, 0, 0, 4, 0, 8, 0, 1, 512, 1, 66, 0, 0]
    );
}

#[test]
fn zero_does_nothing_and_requests_join() {
    let mut ap = Ap126::default();
    assert_eq!(run(&mut ap, &[0], None), [0, 0, 0, 0, 0]);
    assert_eq!(
        run(&mut ap, &[514, 2, 509, 0, 0, 506, 50, 50], None),
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    );
    assert_eq!(ap.gddm.picture.marks.len(), 1);
}

#[test]
fn characters_come_from_the_data_variable() {
    let mut ap = Ap126::default();
    assert_eq!(
        run(&mut ap, &[502, 10, 10, 5], Some("SALES")),
        [0, 0, 0, 0, 0]
    );
    assert_eq!(
        run(&mut ap, &[502, 10, 10, 9], Some("SALES")),
        [20, 1, 7, 0, 0]
    );
    assert_eq!(run(&mut ap, &[502, 10, 10, 5], None), [20, 1, 41, 0, 0]);
}

#[test]
fn the_reasons_ap_126_refuses_a_request() {
    let mut ap = Ap126::default();
    let matrix = Array::new(vec![1, 1], vec![Item::Num(Number::Int(0))]).unwrap();
    assert_eq!(ints(&ap.request(&matrix, None).0), [20, 1, 11, 0, 0]);
    assert_eq!(ints(&ap.request(&chars("AB"), None).0), [20, 1, 13, 0, 0]);
    let wide = Array::new(vec![1, 1], vec![Item::Char('A')]).unwrap();
    assert_eq!(
        ints(&ap.request(&ctl(&[502, 0, 0, 1]), Some(&wide)).0),
        [20, 1, 21, 0, 0]
    );
    assert_eq!(
        ints(&ap.request(&ctl(&[502, 0, 0, 1]), Some(&ctl(&[1]))).0),
        [20, 1, 23, 0, 0]
    );
    assert_eq!(run(&mut ap, &[999], None), [20, 1, 14, 0, 0]);
    assert_eq!(run(&mut ap, &[509, 1], None), [20, 1, 12, 0, 0]);
    assert_eq!(run(&mut ap, &[510, -1], None), [20, 1, 62, 0, 0]);
}

#[test]
fn an_error_stops_the_requests_after_it() {
    let mut ap = Ap126::default();
    assert_eq!(run(&mut ap, &[999, 0], None), [20, 1, 14, 0, 0]);
    // A GDDM error at the threshold, 8, stops them too.
    assert_eq!(run(&mut ap, &[514, 99, 0], None), [8, 8, 0, 0, 0]);
    assert_eq!(
        run(&mut ap, &[-2, 12, 514, 99, 0], None),
        [8, 0, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0, 0]
    );
}

#[test]
fn the_options_are_set_and_queried() {
    let mut ap = Ap126::default();
    assert_eq!(run(&mut ap, &[-7, 4], None), [0, 0, 0, 4, 0, 8, 0, 1, 512]);
    run(&mut ap, &[-2, 4, -5, 100], None);
    assert_eq!(run(&mut ap, &[-7, 4], None)[5..], [4, 0, 1, 104]);
    run(&mut ap, &[-6, 2, -1, 1], None);
    assert_eq!(run(&mut ap, &[-7, 2], None)[5..], [4, 1]);
    assert_eq!(run(&mut ap, &[-7, 5], None), [20, 1, 62, 0, 0]);
    assert_eq!(run(&mut ap, &[-3, 7], None), [20, 1, 61, 0, 0]);
}

#[test]
fn command_1_lists_the_calls_and_their_codes() {
    let mut ap = Ap126::default();
    let (c, d) = ap.request(&ctl(&[-1]), None);
    let c = ints(&c);
    let n = usize::try_from(c[3]).unwrap();
    assert_eq!(c[..3], [0, 0, 0]);
    assert_eq!(c[4], i64::try_from(8 * n).unwrap());
    let names = text(&d.unwrap());
    let at = |name: &str| names.find(name).map(|k| k / 8);
    assert_eq!(c[5 + at("ASREAD  ").unwrap()], 101);
    assert_eq!(c[5 + at("GSCOL   ").unwrap()], 514);
}
