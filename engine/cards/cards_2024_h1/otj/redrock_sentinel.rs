// Generated from the card store by `just card header`: notes go below the end marker.
//! Redrock Sentinel {3}
//! Artifact Creature — Golem, 2/4
//!
//! Defender
//! {2}, {T}, Sacrifice a land: Draw a card and create a Treasure token. (It's an artifact with
//! "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::RedrockSentinel
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Types(Types::LAND)),
        ],
    ))
    .effect(&sequence(&[
        draw(you(), 1),
        create_tokens(you(), &TREASURE, 1),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card()
    .creating(&[&TREASURE]);
