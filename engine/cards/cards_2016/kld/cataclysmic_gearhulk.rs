// Generated from the card store by `just card header`: notes go below the end marker.
//! Cataclysmic Gearhulk {3}{W}{W}
//! Artifact Creature — Construct, 4/5
//!
//! Vigilance
//! When this creature enters, each player chooses an artifact, a creature, an enchantment, and a
//! planeswalker from among the nonland permanents they control, then sacrifices the rest.
// End of the generated card header.
// Provisional (unread 1cc5ab2f4f1c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CataclysmicGearhulk
    .keywords(Keywords::VIGILANCE)
    .abilities(&[when_enters(&keep_by_type_sacrifice_rest(
        each_player(),
        Filter::Not(&Filter::Types(Types::LAND)),
        &[
            Types::ARTIFACT,
            Types::CREATURE,
            Types::ENCHANTMENT,
            Types::PLANESWALKER,
        ],
    ))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::It)])])
    .card();
