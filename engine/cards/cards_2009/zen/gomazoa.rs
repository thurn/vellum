// Generated from the card store by `just card header`: notes go below the end marker.
//! Gomazoa {2}{U}
//! Creature — Jellyfish, 0/3
//!
//! Defender, flying
//! {T}: Put this creature and each creature it's blocking on top of their owners' libraries, then
//! those players shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THIS_AND_BLOCKING: Objects = Objects::And(
    &this(),
    &permanents(Filter::All(&[
        creature(),
        Filter::InCombatWith(CombatSide::BlockedBy, &this()),
    ])),
);

pub static CARD: CardDef = Printed::Gomazoa
    .keywords(Keywords::DEFENDER.union(Keywords::FLYING))
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::TAP])).effect(&sequence(&[
            put_into_library(THIS_AND_BLOCKING, LibraryPosition::Top),
            shuffle(Players::OwnerOf(those())),
        ])),
    ])
    .card();
