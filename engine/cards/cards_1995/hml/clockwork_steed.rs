// Generated from the card store by `just card header`: notes go below the end marker.
//! Clockwork Steed {4}
//! Artifact Creature — Horse, 0/3
//!
//! This creature enters with four +1/+0 counters on it.
//! This creature can't be blocked by artifact creatures.
//! At end of combat, if this creature attacked or blocked this combat, remove a +1/+0 counter from
//! it.
//! {X}, {T}: Put up to X +1/+0 counters on this creature. This ability can't cause the total number
//! of +1/+0 counters on this creature to be greater than four. Activate only during your upkeep.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Four less the counters on it, and X less what X is over that room: the lesser of the two,
// as no amount goes below 0.
static ROOM: Amount = Amount::Difference(
    &Amount::Fixed(4),
    &Amount::Counters(Objects::This, CounterKind::PlusOnePlusZero),
);
static OVER: Amount = Amount::Difference(&Amount::X, &ROOM);
static MOST: Amount = Amount::Difference(&Amount::X, &OVER);

pub static CARD: CardDef = Printed::ClockworkSteed
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOnePlusZero,
            &Amount::Fixed(4),
        )),
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&Filter::Types(Types::ARTIFACT)),
        )),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer))
            .only_if(&Condition::AttackedOrBlockedThisCombat(this()))
            .effect(&remove_counters(this(), CounterKind::PlusOnePlusZero, 1)),
        Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP]))
            .effect(&Effect::Choice(ChoiceEffect::Counters(
                CounterChoice::PutUpTo {
                    objects: this(),
                    kind: CounterKind::PlusOnePlusZero,
                    most: &MOST,
                },
            )))
            .during_your_upkeep(),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
