// Generated from the card store by `just card header`: notes go below the end marker.
//! Lamplighter of Selhoff {4}{U}
//! Creature — Zombie Horror, 3/5
//!
//! When this creature enters, if you control another Zombie, you may draw a card. If you do,
//! discard a card.
// End of the generated card header.
// Phase draft ca20ed203fd5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LamplighterOfSelhoff
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Zombie),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            })),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&sequence(&[
            may(you(), &draw(you(), 1)),
            if_then(Condition::Did, &discard(you(), 1)),
        ]))])
    .card();
