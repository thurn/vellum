// Generated from the card store by `just card header`: notes go below the end marker.
//! Titanoth Rex {7}{G}{G}
//! Creature — Dinosaur Beast, 11/11
//!
//! Trample
//! Cycling {1}{G} ({1}{G}, Discard this card: Draw a card.)
//! When you cycle this card, put a trample counter on target creature you control.
// End of the generated card header.
// Provisional (unread b148004cfc70, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TitanothRex
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::cycling(mana("{1}{G}")),
        Ability::triggered(&Trigger::CYCLED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::Trample, 1)),
    ])
    .card();
