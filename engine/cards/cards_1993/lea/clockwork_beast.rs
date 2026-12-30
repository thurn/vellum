// Generated from the card store by `just card header`: notes go below the end marker.
//! Clockwork Beast {6}
//! Artifact Creature — Beast, 0/4
//!
//! This creature enters with seven +1/+0 counters on it.
//! At end of combat, if this creature attacked or blocked this combat, remove a +1/+0 counter from
//! it.
//! {X}, {T}: Put up to X +1/+0 counters on this creature. This ability can't cause the total number
//! of +1/+0 counters on this creature to be greater than seven. Activate only during your upkeep.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Seven less the counters on it, and X less what X is over that room: the lesser of the two,
// as no amount goes below 0.
static ROOM: Amount = Amount::Difference(
    &Amount::Fixed(7),
    &Amount::Counters(Objects::This, CounterKind::PlusOnePlusZero),
);
static OVER: Amount = Amount::Difference(&Amount::X, &ROOM);
static MOST: Amount = Amount::Difference(&Amount::X, &OVER);

pub static CARD: CardDef = Printed::ClockworkBeast
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOnePlusZero,
            &Amount::Fixed(7),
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
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
