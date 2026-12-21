// Generated from the card store by `just card header`: notes go below the end marker.
//! Thraben Gargoyle {1}
//! Artifact Creature — Gargoyle, 2/2
//!
//! Defender
//! {6}: Transform this creature.
//!
//! Stonewing Antagonizer
//! Artifact Creature — Gargoyle Horror, 4/2
//!
//! Flying
// End of the generated card header.
// Phase draft 3cd23b60c134: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::ThrabenGargoyle,
    PrintedShape::ThrabenGargoyle,
    &[
        Printed::ThrabenGargoyle
            .keywords(Keywords::DEFENDER)
            .abilities(&[Ability::activated(Cost::mana(mana("{6}"))).effect(&transform(this()))]),
        Printed::StonewingAntagonizer.keywords(Keywords::FLYING),
    ],
);
