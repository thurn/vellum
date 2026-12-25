// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Reaper {4}{B}
//! Creature — Phyrexian Zombie, 3/3
//!
//! Whenever this creature becomes blocked by a green creature, destroy that creature. It can't be
//! regenerated.
// End of the generated card header.
// Provisional (unread 36671dd68ad4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::becomes_blocked_by(
    &const {
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::GREEN),
        ])
    },
);

pub static CARD: CardDef = Printed::PhyrexianReaper
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&destroy_without_regeneration(that_card()))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .card();
