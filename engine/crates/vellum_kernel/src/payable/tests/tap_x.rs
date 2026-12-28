//! Mana abilities whose cost taps X chosen permanents.

use vellum_card::{Ability, Amount, Cost, CostPart, Filter, Players, Term, mana};

use super::{CREATURE, Unpayable, ability};
use crate::table::{is_outlet_mana, tap_x_mana};

const TAPS: CostPart = CostPart::tap_x(Filter::Token);
const TAPS_CREATURES: CostPart = CostPart::tap_x(CREATURE);
/// As much mana as its controller has life, which X does not say.
const LIFE_OF_ANY: &[Term] = &[Term::counted_each_of(0b1_1111, Amount::Life(Players::You))];
const X_OF_ANY: &[Term] = &[Term::counted_each_of(0b1_1111, Amount::X)];

fn makes_x(parts: &'static [CostPart]) -> Ability {
    Ability::mana_of(Cost::of_parts(parts), X_OF_ANY)
}

/// "{T}, Pay 2 life, Tap X untapped tokens you control: Add X mana in any combination of colors."
/// The parts may come in any order, and the life may be left out.
#[test]
fn a_mana_ability_taps_x_permanents_beside_its_source() {
    let printed = makes_x(&[CostPart::TAP, CostPart::Life(2), TAPS]);
    let reordered = makes_x(&[TAPS, CostPart::TAP, CostPart::Life(2)]);
    let without_life = makes_x(&[CostPart::TAP, TAPS]);
    for a in [printed, reordered, without_life] {
        assert_eq!(ability(&a), Ok(()));
        assert_eq!(tap_x_mana(&a).map(|taps| taps.filter), Some(Filter::Token));
        // Its controller picks as many as they like, which no outlet of a payment can say.
        assert!(!is_outlet_mana(&a));
    }
}

/// Every other part of the cost is refused, as is a second of any part, a cost with mana, and an
/// ability whose mana X does not say.
#[test]
fn a_mana_ability_that_taps_x_permanents_has_no_other_cost() {
    let refused = |a: Ability| {
        assert!(tap_x_mana(&a).is_none());
        assert_eq!(ability(&a), Err(Unpayable::ManaAbility));
    };
    refused(makes_x(&[TAPS]));
    refused(makes_x(&[CostPart::TAP, TAPS, CostPart::SACRIFICE]));
    refused(makes_x(&[CostPart::TAP, TAPS, TAPS_CREATURES]));
    refused(makes_x(&[
        CostPart::TAP,
        TAPS,
        CostPart::Life(1),
        CostPart::Life(1),
    ]));
    refused(Ability::mana_of(
        Cost::of(mana("{1}"), &[CostPart::TAP, TAPS]),
        X_OF_ANY,
    ));
    refused(Ability::mana_of(
        Cost::of_parts(&[CostPart::TAP, TAPS]),
        LIFE_OF_ANY,
    ));
}
