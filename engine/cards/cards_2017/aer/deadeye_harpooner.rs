// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadeye Harpooner {2}{W}
//! Creature — Dwarf Warrior, 2/2
//!
//! Revolt — When this creature enters, if a permanent left the battlefield under your control this
//! turn, destroy target tapped creature an opponent controls.
// End of the generated card header.
// Provisional (unread 694baaa4ade3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeadeyeHarpooner
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::PermanentsLeft, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .revolt()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
                Filter::Tapped,
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
