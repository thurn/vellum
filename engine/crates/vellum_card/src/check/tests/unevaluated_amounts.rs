//! A comparison with an amount is accepted only where a reader evaluates the amount, since any
//! other would compare with X.

use super::*;
use crate::continuous::{LayerSpec, Modification};
use crate::effect::Comparison;
use crate::effect::build::{draw, permanents, you};
use crate::filter::{Stat, StatValue};
use crate::{Cost, CostPart, Players, Subject, TriggerEvent};

const IN_HAND: Amount = Amount::Count(&Objects::CardsIn {
    players: &Players::You,
    zones: &[Zone::Hand],
});
/// "With power greater than the number of cards in your hand".
const BIGGER: Filter = Filter::stat(
    Stat::Power,
    Comparison::MoreThan,
    StatValue::Amount(&IN_HAND),
);

/// "Whenever a creature with power greater than the number of cards in your hand enters" would act
/// as "with power greater than 0". The matcher of a cast alone evaluates the amount.
#[test]
fn only_a_cast_triggers_subject_compares_with_an_amount() {
    static DRAW: Effect = draw(you(), 1);
    static ENTERS: [Ability; 1] =
        [
            Ability::triggered(&Trigger::of(TriggerEvent::Enters, Subject::A(BIGGER)))
                .effect(&DRAW),
        ];
    static CASTS: [Ability; 1] =
        [Ability::triggered(&Trigger::casts(Players::You, BIGGER)).effect(&DRAW)];
    assert!(matches!(checked(&ENTERS), Err(Malformed::StatValue(_))));
    assert_eq!(checked(&CASTS), Ok(()));
}

/// The layers read a static ability's set with no resolution to evaluate the amount.
#[test]
fn a_static_abilitys_set_compares_with_no_amount() {
    static BONUS: [Ability; 1] = [Ability::static_ability(&LayerSpec {
        affected: permanents(BIGGER),
        condition: None,
        modifications: &[Modification::ModifyPtBy {
            power: &Amount::Fixed(1),
            toughness: &Amount::Fixed(1),
            signs: crate::continuous::PtSigns::Plus,
        }],
    })];
    assert!(matches!(checked(&BONUS), Err(Malformed::StatValue(_))));
}

/// Nothing evaluates an amount while a cost is paid.
#[test]
fn a_cost_compares_with_no_amount() {
    static DRAW: Effect = draw(you(), 1);
    static SACRIFICE: Cost = Cost::of_parts(&[CostPart::sacrifice(BIGGER)]);
    static ACTIVATED: [Ability; 1] = [Ability::activated(SACRIFICE).effect(&DRAW)];
    assert!(matches!(checked(&ACTIVATED), Err(Malformed::StatValue(_))));
}
