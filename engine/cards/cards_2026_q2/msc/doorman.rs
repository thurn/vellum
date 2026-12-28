// Generated from the card store by `just card header`: notes go below the end marker.
//! Doorman {1}{G}
//! Legendary Creature — Mutant Hero, 2/3
//!
//! {T}: Until end of turn, target creature can't be blocked by creatures with power 2 or less
//! and/or Walls.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Doorman
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &blocked_by(
                target(),
                BlockedBy::Matching(&Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(2)]),
                    Filter::Subtype(Subtype::Wall),
                ])),
            ),
            Duration::EndOfTurn,
        ))])
    .card();
