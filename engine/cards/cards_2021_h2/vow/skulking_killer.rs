// Generated from the card store by `just card header`: notes go below the end marker.
//! Skulking Killer {3}{B}
//! Creature — Vampire Assassin, 4/2
//!
//! When this creature enters, target creature an opponent controls gets -2/-2 until end of turn if
//! that opponent controls no other creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIR_CREATURES: Amount = Amount::Count(&Objects::InZoneOf {
    zone: Zone::Battlefield,
    players: &Players::ControllerOf(target()),
    filter: creature(),
});

pub static CARD: CardDef = Printed::SkulkingKiller
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Whose(&Players::EachOpponent),
        ])))
        .effect(&if_then(
            // The target is one of them, so one creature means no other.
            Condition::Compare(THEIR_CREATURES, Comparison::AtMost, Amount::Fixed(1)),
            &modify(
                target(),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            ),
        ))])
    .card();
