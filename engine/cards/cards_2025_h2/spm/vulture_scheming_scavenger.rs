// Generated from the card store by `just card header`: notes go below the end marker.
//! Vulture, Scheming Scavenger {5}{U/B}
//! Legendary Creature — Human Artificer Villain, 4/6
//!
//! Flying
//! Whenever Vulture attacks, other Villains you control gain flying until end of turn.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VultureSchemingScavenger
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&modify(
        Objects::Other(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Villain),
        ]))),
        &[Modification::AddKeywords(Keywords::FLYING)],
        Duration::EndOfTurn,
    ))])
    .card();
