// Generated from the card store by `just card header`: notes go below the end marker.
//! Sonorous Howlbonder {1}{B/R}{B/R}
//! Creature — Human Warrior, 2/2
//!
//! Menace
//! Each creature you control with menace can't be blocked except by three or more creatures.
// End of the generated card header.
// Provisional (unread 7e1d7cfa44bb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SonorousHowlbonder
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Keywords(Keywords::MENACE),
            ]),
        },
        BlockedBy::AtLeast(3),
    ))])
    .card();
