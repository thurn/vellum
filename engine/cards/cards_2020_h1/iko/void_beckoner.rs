// Generated from the card store by `just card header`: notes go below the end marker.
//! Void Beckoner {6}{B}{B}
//! Creature — Nightmare Horror, 8/8
//!
//! Deathtouch
//! Cycling {2}{B} ({2}{B}, Discard this card: Draw a card.)
//! When you cycle this card, put a deathtouch counter on target creature you control.
// End of the generated card header.
// Provisional (unread 2ebe0c518c7f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoidBeckoner
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::cycling(mana("{2}{B}")),
        Ability::triggered(&Trigger::CYCLED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::Deathtouch, 1)),
    ])
    .card();
