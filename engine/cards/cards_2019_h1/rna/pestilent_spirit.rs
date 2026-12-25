// Generated from the card store by `just card header`: notes go below the end marker.
//! Pestilent Spirit {2}{B}
//! Creature — Spirit, 3/2
//!
//! Menace, deathtouch
//! Instant and sorcery spells you control have deathtouch. (Any amount of damage they deal to a
//! creature is enough to destroy it.)
// End of the generated card header.
// Provisional (unread f167b83d2635, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PestilentSpirit
    .keywords(Keywords::DEATHTOUCH.union(Keywords::MENACE))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Everywhere(Filter::All(&[
            Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
            Filter::Whose(&Players::You),
            Filter::InZone(Zone::Stack),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
    })])
    .card();
