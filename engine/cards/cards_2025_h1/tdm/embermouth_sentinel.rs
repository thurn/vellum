// Generated from the card store by `just card header`: notes go below the end marker.
//! Embermouth Sentinel {2}
//! Artifact Creature — Chimera, 2/1
//!
//! When this creature enters, you may search your library for a basic land card, reveal it, then
//! shuffle and put that card on top. If you control a Dragon, put that card onto the battlefield
//! tapped instead.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC_LAND: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Supertypes(Supertypes::BASIC),
]);

const YOU_CONTROL_A_DRAGON: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Dragon),
        yours(),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::EmbermouthSentinel
    .abilities(&[when_enters(&may(
        you(),
        &if_else(
            YOU_CONTROL_A_DRAGON,
            &search(you(), BASIC_LAND, Found::OntoBattlefieldTapped),
            &search(you(), BASIC_LAND, Found::RevealOnTopAfterShuffle),
        ),
    ))])
    .card();
