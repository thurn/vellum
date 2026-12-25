// Generated from the card store by `just card header`: notes go below the end marker.
//! Loxodon Gatekeeper {2}{W}{W}
//! Creature — Elephant Soldier, 2/3
//!
//! Artifacts, creatures, and lands your opponents control enter tapped.
// End of the generated card header.
// Provisional (unread d38600a71e6c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoxodonGatekeeper
    .abilities(&[Ability::replacing(&Replacement::enter_tapped(
        &Filter::All(&[
            Filter::Types(Types::ARTIFACT.union(Types::CREATURE).union(Types::LAND)),
            Filter::Whose(&Players::EachOpponent),
        ]),
    ))])
    .card();
