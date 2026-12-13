//! APL2's operators in (E) '95, on any function and any array, as the
//! APL2 Language Reference (1994) gives them in chapter 5: each,
//! reduction and scan of nested arrays, n-wise reduction, the outer
//! and inner products with any functions, and an axis on a dyadic
//! scalar function. Checked by match where the display is not what is
//! tested.

use apl_e95_session::Session;

fn one(line: &str) -> Vec<String> {
    Session::default().respond(line).lines
}

/// Each line's last output line, in one session.
fn run(lines: &[&str]) -> Vec<String> {
    let mut s = Session::default();
    lines
        .iter()
        .map(|l| s.respond(l).lines.last().cloned().unwrap_or_default())
        .collect()
}

#[test]
fn each_applies_a_function_to_every_item() {
    assert_eq!(one("(⍴¨'AB' (1 2 3))≡(,2)(,3)"), ["1"]);
    assert_eq!(one("1 2+¨3 4"), ["4 6"]);
    assert_eq!(one("(1 2⍴¨'AB')≡(,'A')('BB')"), ["1"]);
    assert_eq!(one("(2↑¨(1 2 3)(4 5 6))≡(1 2)(4 5)"), ["1"]);
    assert_eq!(one("(3↑¨'AB' 'C')≡'AB ' 'C  '"), ["1"]);
    assert_eq!(one("(⌽¨⊂1 2)≡⊂2 1"), ["1"]);
    assert_eq!(
        one("1 2 3+¨4 5"),
        ["LENGTH ERROR", "      1 2 3+¨4 5", "           ^"]
    );
}

#[test]
fn each_takes_a_defined_function_or_a_derived_one() {
    assert_eq!(
        run(&["∇Z←TWICE X", "Z←X,X∇", "(TWICE¨'A' (1 2))≡('AA')(1 2 1 2)"])[2],
        "1"
    );
    assert_eq!(one("⌈/¨(1 5)(7 2)"), ["5 7"]);
    assert_eq!(one("(+\\¨(1 2 3)(4 5))≡(1 3 6)(4 9)"), ["1"]);
}

#[test]
fn an_empty_each_keeps_a_prototype() {
    assert_eq!(one("⍴⍴¨⍳0"), ["0"]);
    assert_eq!(one("(↑⍴¨0⍴⊂1 2)≡,0"), ["1"]);
}

#[test]
fn reduction_and_scan_of_nested_arrays() {
    assert_eq!(one("(+/(1 2)(3 4))≡⊂4 6"), ["1"]);
    assert_eq!(one("(,/'AB' 'CD' 'EF')≡⊂'ABCDEF'"), ["1"]);
    assert_eq!(one("(+\\(1 2)(3 4))≡(1 2)(4 6)"), ["1"]);
    assert_eq!(one("(,\\'AB' 'CD')≡'AB' 'ABCD'"), ["1"]);
    assert_eq!(one("+⌿2 2⍴(1 2) 3 (4 5) 6"), [" 5 7  9 "]);
    assert_eq!(one("(×/0↑(1 2)(3 4))≡⊂1 1"), ["1"]);
    assert_eq!(one("+/⍳0"), ["0"]);
    assert_eq!(one("⌊/⍳0"), ["1.797693135E308"]);
}

#[test]
fn reduction_and_scan_with_a_defined_function() {
    assert_eq!(
        run(&["∇Z←A PLUS B", "Z←A+B∇", "PLUS/1 2 3 4", "PLUS\\1 2 3"])[2..],
        ["10", "1 3 6"]
    );
    assert_eq!(run(&["∇Z←A MINUS B", "Z←A-B∇", "MINUS/1 2 3"])[2], "2");
}

#[test]
fn n_wise_reduction() {
    assert_eq!(one("2+/1 2 3 4"), ["3 5 7"]);
    assert_eq!(one("3+/1 2 3 4"), ["6 9"]);
    assert_eq!(one("¯2-/1 4 9"), ["3 5"]);
    assert_eq!(one("2-/1 4 9"), ["¯3 ¯5"]);
    assert_eq!(one("0+/1 2"), ["0 0 0"]);
    assert_eq!(one("2+⌿3 2⍴⍳6"), ["4  6", "8 10"]);
    assert_eq!(one("(2,/'AB' 'CD' 'EF')≡'ABCD' 'CDEF'"), ["1"]);
    assert_eq!(
        one("5+/1 2 3"),
        ["LENGTH ERROR", "      5+/1 2 3", "       ^"]
    );
}

#[test]
fn outer_product_with_any_function() {
    assert_eq!(one("1 2∘.+10 20"), ["11 21", "12 22"]);
    assert_eq!(one("((1 2)∘.,3 4)≡2 2⍴(1 3)(1 4)(2 3)(2 4)"), ["1"]);
    assert_eq!(one("(1 2∘.⍴'AB')≡2 2⍴(,'A')(,'B')'AA' 'BB'"), ["1"]);
    assert_eq!(one("⍴(⍳3)∘.↑⊂'ABC'"), ["3"]);
    assert_eq!(
        one("((1 2)(3 4)∘.+1 10)≡2 2⍴(2 3)(11 12)(4 5)(13 14)"),
        ["1"]
    );
}

#[test]
fn inner_product_with_any_functions() {
    assert_eq!(one("1 2 3+.×4 5 6"), ["32"]);
    assert_eq!(one("(2 2⍴⍳4)+.×2 2⍴⍳4"), [" 7 10", "15 22"]);
    assert_eq!(one("((1 2)(3 4)+.×(5 6)(7 8))≡⊂26 44"), ["1"]);
    assert_eq!(one("'ABC'∧.='ABC'"), ["1"]);
    assert_eq!(one("(2 3⍴'ABCDEF')∧.=3 2⍴'ADBECF'"), ["1 0", "0 1"]);
    assert_eq!(one("(1 2,.,3 4)≡⊂1 2 3 4"), ["1"]);
}

#[test]
fn an_axis_on_a_dyadic_scalar_function() {
    assert_eq!(one("1 2+[1]2 3⍴⍳6"), ["2 3 4", "6 7 8"]);
    assert_eq!(one("10 20 30×[2]2 3⍴1"), ["10 20 30", "10 20 30"]);
    assert_eq!(one("(2 3⍴⍳6)-[1]1 2"), ["0 1 2", "2 3 4"]);
    assert_eq!(
        one("1 2 3+[1]2 3⍴⍳6"),
        ["LENGTH ERROR", "      1 2 3+[1]2 3⍴⍳6", "           ^"]
    );
}
