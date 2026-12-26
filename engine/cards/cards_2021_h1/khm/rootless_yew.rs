// Generated from the card store by `just card header`: notes go below the end marker.
//! Rootless Yew {3}{G}{G}
//! Creature — Treefolk, 5/4
//!
//! When this creature dies, search your library for a creature card with power or toughness 6 or
//! greater, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RootlessYew
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&search(
        you(),
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::AnyOf(&[power_at_least(6), toughness_at_least(6)]),
        ]),
        Found::RevealToHand,
    ))])
    .card();
