//! Reading the power and toughness of what an ability triggered on after an instruction has moved it
//! (see CR 608.2h).

use super::checked;
use crate::Players;
use crate::ability::Ability;
use crate::check::Malformed;
use crate::effect::build::{creature, destroy, exile, sequence, that_card, you};
use crate::effect::{Amount, Effect};
use crate::filter::Filter;
use crate::trigger::Trigger;

const fn then_gains(first: Effect, amount: Amount) -> [Effect; 2] {
    [
        first,
        Effect::GainLife {
            player: you(),
            amount,
        },
    ]
}

/// A permanent keeps its power and toughness as it leaves. A spell keeps neither, and no other
/// number is read of what has left.
#[test]
fn only_a_permanents_power_and_toughness_are_read_after_it_was_moved() {
    const BLOCKS: Trigger = Trigger::blocks_or_becomes_blocked_by(&const { creature() });
    const CASTS: Trigger = Trigger::casts(Players::You, Filter::Any);
    const POWER: &[Ability] = &[Ability::triggered(&BLOCKS).effect(&sequence(
        &const { then_gains(destroy(that_card()), Amount::Power(that_card())) },
    ))];
    const TOUGHNESS: &[Ability] = &[Ability::triggered(&BLOCKS).effect(&sequence(
        &const { then_gains(destroy(that_card()), Amount::Toughness(that_card())) },
    ))];
    const MANA_VALUE: &[Ability] = &[Ability::triggered(&BLOCKS).effect(&sequence(
        &const { then_gains(destroy(that_card()), Amount::ManaValue(that_card())) },
    ))];
    const SPELL: &[Ability] = &[Ability::triggered(&CASTS).effect(&sequence(
        &const { then_gains(exile(that_card()), Amount::Power(that_card())) },
    ))];
    assert_eq!(checked(POWER), Ok(()));
    assert_eq!(checked(TOUGHNESS), Ok(()));
    assert_eq!(checked(MANA_VALUE), Err(Malformed::LastKnown));
    assert_eq!(checked(SPELL), Err(Malformed::LastKnown));
}

/// Dovescape counters a noncreature spell and then counts its mana value: a spell keeps its mana
/// value, with the X announced for it, after it leaves the stack. A card a permanent became does not.
#[test]
fn a_cast_spells_mana_value_is_read_after_it_was_countered() {
    const CASTS: Trigger = Trigger::casts(Players::EachPlayer, Filter::Any);
    const SPELL: &[Ability] = &[Ability::triggered(&CASTS).effect(&sequence(
        &const { then_gains(exile(that_card()), Amount::ManaValue(that_card())) },
    ))];
    assert_eq!(checked(SPELL), Ok(()));
}
