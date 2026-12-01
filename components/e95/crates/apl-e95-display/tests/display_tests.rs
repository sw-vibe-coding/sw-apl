use apl_e95_display::display;
use apl_e95_value::{Array, Item, Number};

fn ints(shape: &[usize], v: &[i64]) -> Array {
    Array::new(
        shape.to_vec(),
        v.iter().map(|&n| Item::Num(Number::Int(n))).collect(),
    )
    .expect("fits")
}

#[test]
fn vectors_and_matrices() {
    assert_eq!(display(&ints(&[3], &[1, -2, 3]), 10), ["1 ¯2 3"]);
    assert_eq!(display(&ints(&[0], &[]), 10), [""]);
    assert_eq!(
        display(&ints(&[2, 2], &[1, 100, 22, 3]), 10),
        [" 1 100", "22   3"]
    );
}

#[test]
fn planes_are_set_apart() {
    let a = ints(&[2, 1, 2], &[1, 2, 3, 4]);
    assert_eq!(display(&a, 10), ["1 2", "", "3 4"]);
    let b = ints(&[2, 2, 1, 1], &[1, 2, 3, 4]);
    assert_eq!(display(&b, 10), ["1", "", "2", "", "", "3", "", "4"]);
}

#[test]
fn characters_run_together_and_numbers_are_set_off() {
    let v = Array::vector(vec![
        Item::Char('A'),
        Item::Char('B'),
        Item::Num(Number::Int(5)),
        Item::Char('C'),
    ]);
    assert_eq!(display(&v, 10), ["AB 5 C"]);
}
