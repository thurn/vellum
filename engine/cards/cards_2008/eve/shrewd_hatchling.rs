// Generated from the card store by `just card header`: notes go below the end marker.
//! Shrewd Hatchling {3}{U/R}
//! Creature — Elemental, 6/6
//!
//! This creature enters with four -1/-1 counters on it.
//! {U/R}: Target creature can't block this creature this turn.
//! Whenever you cast a blue spell, remove a -1/-1 counter from this creature.
//! Whenever you cast a red spell, remove a -1/-1 counter from this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShrewdHatchling
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::MinusOne,
            &Amount::Fixed(4),
        )),
        Ability::activated(Cost::mana(mana("{U/R}")))
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &blocked_by(this(), BlockedBy::Matching(&Filter::OneOf(&target()))),
                Duration::EndOfTurn,
            )),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::BLUE)))
            .effect(&remove_counters(this(), CounterKind::MinusOne, 1)),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::RED)))
            .effect(&remove_counters(this(), CounterKind::MinusOne, 1)),
    ])
    .card();
