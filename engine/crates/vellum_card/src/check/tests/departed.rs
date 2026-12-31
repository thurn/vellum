//! Reading the power and toughness of what an ability triggered on after an instruction has moved it
//! (see CR 608.2h).

use super::checked;
use crate::{Players, TurnStep};
use crate::ability::Ability;
use crate::check::Malformed;
use crate::effect::build::{
    carried_object, creature, delay_with, destroy, exile, may, return_to_battlefield,
    return_to_hand, sequence, that_card, that_card_from_your_graveyard, you,
};
use crate::effect::{Amount, Effect};
use crate::filter::Filter;
use crate::trigger::{Subject, Trigger, TriggerEvent};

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

/// "Whenever a creature dies, return that card to its owner's hand": the card is in the graveyard,
/// where only the reference to that zone finds it. "When enchanted creature dies" finds it with
/// either.
#[test]
fn a_dies_trigger_moves_the_card_in_the_graveyard() {
    const DIES: Trigger = Trigger::of(TriggerEvent::Dies, Subject::A(creature()));
    const HOST_DIES: Trigger = Trigger::of(TriggerEvent::Dies, Subject::AttachedTo);
    const PERMANENT: &[Ability] = &[Ability::triggered(&DIES).effect(&return_to_hand(that_card()))];
    const CARD: &[Ability] =
        &[Ability::triggered(&DIES).effect(&return_to_hand(that_card_from_your_graveyard()))];
    const HOST: &[Ability] = &[Ability::triggered(&HOST_DIES).effect(&return_to_hand(that_card()))];
    assert_eq!(checked(PERMANENT), Err(Malformed::Departed));
    assert_eq!(checked(CARD), Ok(()));
    assert_eq!(checked(HOST), Ok(()));
}

/// "Whenever a creature dies, return that card at the beginning of the next end step": a delayed
/// ability that carries the permanent returns nothing, so it must carry the card.
#[test]
fn a_delayed_return_after_a_death_carries_the_card() {
    const DIES: Trigger = Trigger::of(TriggerEvent::Dies, Subject::A(creature()));
    const HOST_DIES: Trigger = Trigger::of(TriggerEvent::Dies, Subject::AttachedTo);
    const AT_END: Trigger = Trigger::step(TurnStep::End, Players::EachPlayer).next();
    const RETURN: Ability = Ability::triggered(&AT_END)
        .effect(&may(you(), &return_to_battlefield(carried_object())));
    const PERMANENT: &[Ability] = &[
        Ability::triggered(&DIES).effect(&delay_with(1, that_card())),
        RETURN,
    ];
    const CARD: &[Ability] = &[
        Ability::triggered(&DIES).effect(&delay_with(1, that_card_from_your_graveyard())),
        RETURN,
    ];
    const HOST: &[Ability] = &[
        Ability::triggered(&HOST_DIES).effect(&delay_with(1, that_card())),
        RETURN,
    ];
    assert_eq!(checked(PERMANENT), Err(Malformed::Departed));
    assert_eq!(checked(CARD), Ok(()));
    assert_eq!(checked(HOST), Ok(()));
}
