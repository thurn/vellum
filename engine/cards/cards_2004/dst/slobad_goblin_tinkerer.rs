// Generated from the card store by `just card header`: notes go below the end marker.
//! Slobad, Goblin Tinkerer {1}{R}
//! Legendary Creature — Goblin Artificer, 1/2
//!
//! Sacrifice an artifact: Target artifact gains indestructible until end of turn.
// End of the generated card header.
// Provisional (unread 1b132ce6d5e7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlobadGoblinTinkerer
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::ARTIFACT,
        ))]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
