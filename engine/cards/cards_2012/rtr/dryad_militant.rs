// Generated from the card store by `just card header`: notes go below the end marker.
//! Dryad Militant {G/W}
//! Creature — Dryad Soldier, 2/1
//!
//! ({G/W} can be paid with either {G} or {W}.)
//! If an instant or sorcery card would be put into a graveyard from anywhere, exile it instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DryadMilitant
    .abilities(&[Ability::replacing(&Replacement::put_into(
        &Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
        Zone::Graveyard,
        Zone::Exile,
    ))])
    .card();
