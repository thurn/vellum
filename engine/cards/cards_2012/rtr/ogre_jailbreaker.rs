// Generated from the card store by `just card header`: notes go below the end marker.
//! Ogre Jailbreaker {3}{B}
//! Creature — Ogre Rogue, 4/4
//!
//! Defender
//! This creature can attack as though it didn't have defender as long as you control a Gate.
// End of the generated card header.
// Provisional (unread 049539e5446e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OgreJailbreaker
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::rule_change(&attack_despite_defender(Objects::This)).only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Gate),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
    ])
    .card();
