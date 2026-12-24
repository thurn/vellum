//! An optional payment that offers a discard or mana takes exactly those two ways.

use crate::check::Malformed;
use crate::check::costs::may_pay_cost;
use crate::cost::{Cost, CostPart};
use crate::filter::Filter;
use crate::mana::{ManaCost, mana};

const DISCARD: Cost = Cost::of_parts(&[CostPart::discard(Filter::Any)]);
const TWO: Cost = Cost::mana(ManaCost::generic(2));
const NOTHING: Cost = Cost::mana(ManaCost::NONE);
const X: Cost = Cost::mana(mana("{X}"));
const LIFE: Cost = Cost::of_parts(&[CostPart::Life(2)]);

#[test]
fn a_discard_or_mana_is_accepted_in_either_order() {
    for cost in [
        Cost::of_parts(const { &[CostPart::OneOf(&[DISCARD, TWO])] }),
        Cost::of_parts(const { &[CostPart::OneOf(&[TWO, DISCARD])] }),
    ] {
        assert_eq!(may_pay_cost(&cost), Ok(()), "{cost:?}");
    }
}

#[test]
fn other_choices_of_costs_are_refused() {
    for cost in [
        Cost::of_parts(const { &[CostPart::OneOf(&[DISCARD, DISCARD])] }),
        Cost::of_parts(const { &[CostPart::OneOf(&[TWO, TWO])] }),
        Cost::of_parts(const { &[CostPart::OneOf(&[DISCARD, NOTHING])] }),
        Cost::of_parts(const { &[CostPart::OneOf(&[DISCARD, X])] }),
        Cost::of_parts(const { &[CostPart::OneOf(&[DISCARD, LIFE])] }),
    ] {
        assert_eq!(may_pay_cost(&cost), Err(Malformed::MayPayCost), "{cost:?}");
    }
}
