// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Slayer {3}{B}
//! Creature — Phyrexian Minion, 2/2
//!
//! Flying
//! Whenever this creature becomes blocked by a white creature, destroy that creature. It can't be
//! regenerated.
// End of the generated card header.
// Provisional (unread cf4bcfd54567, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::becomes_blocked_by(
    &const {
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::WHITE),
        ])
    },
);

pub static CARD: CardDef = Printed::PhyrexianSlayer
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&destroy_without_regeneration(that_card()))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .card();
