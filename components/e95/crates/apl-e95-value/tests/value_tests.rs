use apl_e95_value::{Array, Item, Number, flat, from_flat};

#[test]
fn a_simple_scalar_is_its_own_item_and_anything_else_is_enclosed() {
    assert_eq!(
        Item::of(Array::number(Number::Int(3))),
        Item::Num(Number::Int(3))
    );
    let v = Array::vector(vec![Item::Char('A'), Item::Char('B')]);
    assert!(!Item::of(v.clone()).simple());
    assert_eq!(Item::of(v.clone()).array(), v);
}

#[test]
fn simple_arrays_cross_to_the_flat_array_and_back() {
    let v = Array::vector(vec![Item::Num(Number::Int(1)), Item::Num(Number::Int(2))]);
    assert_eq!(from_flat(flat(&v).expect("numbers cross")), v);
    let mixed = Array::vector(vec![Item::Num(Number::Int(1)), Item::Char('A')]);
    assert!(flat(&mixed).is_none(), "a mixed array stays");
    assert!(Array::new(vec![2], vec![Item::Char('A')]).is_err());
}
