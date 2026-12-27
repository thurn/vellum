//! Recover takes only the costs its effect can ask for as it resolves.

use crate::ability::Ability;
use crate::check::Malformed;
use crate::cost::{Cost, CostPart};
use crate::definition::{CardDef, Face, Shape};
use crate::effect::{Amount, Effect, KeywordEffect, Players};
use crate::mana::ManaCost;
use crate::trigger::Trigger;

/// "Half your life", with how it rounds.
const fn half(round_up: bool) -> Amount {
    Amount::Half {
        of: &Amount::Life(Players::You),
        round_up,
    }
}

fn check(ability: Ability) -> Result<(), Malformed> {
    let abilities: &'static [Ability] = Box::leak(Box::new([ability]));
    let face: &'static Face = Box::leak(Box::new(Face::EMPTY.abilities(abilities)));
    CardDef {
        name: "Test",
        shape: Shape::Single,
        faces: std::slice::from_ref(face),
        tokens: &[],
    }
    .check()
}

#[test]
fn recover_takes_mana_or_half_your_life_rounded_up() {
    for cost in [
        Cost::mana(ManaCost::generic(2)),
        Cost::part(&const { CostPart::LifeFor(&half(true)) }),
    ] {
        assert_eq!(check(Ability::recover(cost)), Ok(()), "{cost:?}");
    }
}

#[test]
fn recover_refuses_other_costs_and_an_effect_outside_recover() {
    let x = ManaCost {
        x: 1,
        ..ManaCost::NONE
    };
    for cost in [
        Cost::NONE,
        Cost::mana(x),
        Cost::part(&CostPart::Life(2)),
        Cost::part(&const { CostPart::LifeFor(&half(false)) }),
        Cost::of(
            ManaCost::generic(1),
            &const { [CostPart::LifeFor(&half(true))] },
        ),
    ] {
        assert!(check(Ability::recover(cost)).is_err(), "{cost:?}");
    }
    let outside = Ability::triggered(&Trigger::DIES)
        .effect(&const { Effect::Keyword(&KeywordEffect::Recover) });
    assert_eq!(check(outside), Err(Malformed::MayPayCost));
}
