// Generated from the card store by `just card header`: notes go below the end marker.
//! Kismet {3}{W}
//! Enchantment
//!
//! Artifacts, creatures, and lands your opponents control enter tapped.
// End of the generated card header.
// Provisional (unread 7569fd918334, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Kismet
    .abilities(&[Ability::replacing(&Replacement::enter_tapped(
        &Filter::All(&[
            Filter::Types(Types::ARTIFACT.union(Types::CREATURE).union(Types::LAND)),
            Filter::Whose(&Players::EachOpponent),
        ]),
    ))])
    .card();
