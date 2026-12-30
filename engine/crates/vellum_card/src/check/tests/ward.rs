//! Ward takes only the costs its effect can ask for as it resolves.

use crate::CounterKind;
use crate::ability::Ability;
use crate::check::Malformed;
use crate::cost::{Cost, CostPart};
use crate::definition::{CardDef, Face, Shape};
use crate::effect::{Amount, Effect, Players, StackEffect};
use crate::filter::Filter;
use crate::mana::ManaCost;
use crate::trigger::Trigger;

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

const DISCARD_OR_PAY: CostPart = CostPart::OneOf(&[
    Cost::part(&const { CostPart::discard(Filter::Any) }),
    Cost::mana(ManaCost::generic(2)),
]);

/// "Ward {X}, where X is the number of experience counters you have."
const EXPERIENCE: CostPart = CostPart::GenericFor(&Amount::PlayerCounters(
    Players::You,
    CounterKind::Experience,
));

#[test]
fn ward_takes_mana_life_both_a_discard_or_sacrifices() {
    let allowed = [
        Cost::mana(ManaCost::generic(4)),
        Cost::part(&CostPart::Life(2)),
        Cost::of(ManaCost::generic(2), &[CostPart::Life(2)]),
        Cost::part(&const { CostPart::discard(Filter::Any) }),
        Cost::part(&const { CostPart::sacrifice(Filter::Any) }),
        Cost::part(&const { CostPart::sacrifice_n(Filter::Any, 2) }),
        Cost::part(&CostPart::GetPoison(5)),
        Cost::part(&EXPERIENCE),
        Cost::part(&DISCARD_OR_PAY),
    ];
    for cost in allowed {
        assert_eq!(check(Ability::ward(cost)), Ok(()), "{cost:?}");
    }
}

#[test]
fn ward_refuses_other_costs_and_an_effect_outside_ward() {
    let x = ManaCost {
        x: 1,
        ..ManaCost::NONE
    };
    let refused = [
        Cost::NONE,
        Cost::mana(x),
        Cost::of(
            ManaCost::generic(1),
            &const { [CostPart::discard(Filter::Any)] },
        ),
        Cost::part(&CostPart::Life(0)),
        Cost::part(&CostPart::GetPoison(0)),
    ];
    for cost in refused {
        assert_eq!(
            check(Ability::ward(cost)),
            Err(Malformed::WardCost),
            "{cost:?}"
        );
    }
    let elsewhere = Ability::triggered(&Trigger::BECOMES_TARGET)
        .effect(&const { Effect::OnStack(StackEffect::Ward) });
    assert_eq!(check(elsewhere), Err(Malformed::WardCost));
}
