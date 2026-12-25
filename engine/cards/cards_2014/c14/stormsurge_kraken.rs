// Generated from the card store by `just card header`: notes go below the end marker.
//! Stormsurge Kraken {3}{U}{U}
//! Creature — Kraken, 5/5
//!
//! Hexproof
//! Lieutenant — As long as you control your commander, this creature gets +2/+2 and has "Whenever
//! this creature becomes blocked, you may draw two cards."
// End of the generated card header.
// Provisional (unread e8de95e33a2b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormsurgeKraken
    .keywords(Keywords::HEXPROOF)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Commander,
                    Filter::Owned(&Players::You),
                    Filter::Whose(&Players::You),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::ModifyPt(2, 2), Modification::grant(0)],
    })
    .lieutenant()])
    .grants(&[Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&may(you(), &draw(you(), 2)))])
    .card();
