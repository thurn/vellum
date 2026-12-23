// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider-Woman, Stunning Savior {1}{W/U}
//! Legendary Creature — Spider Human Hero, 2/2
//!
//! Flying
//! Venom Blast — Artifacts and creatures your opponents control enter tapped.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Artifacts and creatures your opponents control."
const OPPOSING: Filter = Filter::All(&[
    Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
    Filter::Whose(&Players::EachOpponent),
]);

pub static CARD: CardDef = Printed::SpiderWomanStunningSavior
    .keywords(Keywords::FLYING)
    .flavor_words(&[FlavorWord::new(0, "Venom Blast")])
    .abilities(&[Ability::replacing(&Replacement::enter_tapped(&OPPOSING))])
    .card();
