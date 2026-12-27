// Generated from the card store by `just card header`: notes go below the end marker.
//! Eternal Dominion {7}{U}{U}{U}
//! Sorcery
//!
//! Search target opponent's library for an artifact, creature, enchantment, or land card. Put that
//! card onto the battlefield under your control. Then that player shuffles.
//! Epic (For the rest of the game, you can't cast spells. At the beginning of each of your upkeeps,
//! copy this spell except for its epic ability. You may choose a new target for the copy.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EternalDominion
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::opponent())
            .effect(&Effect::SearchZones {
                searcher: Players::You,
                owner: &target_player(),
                zones: &[Zone::Library],
                filter: Filter::Types(
                    Types::ARTIFACT
                        .union(Types::CREATURE)
                        .union(Types::ENCHANTMENT)
                        .union(Types::LAND),
                ),
                count: Amount::Fixed(1),
                found: Found::ThatCardOntoBattlefield,
                either: false,
            }),
        Ability::epic(),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::StopThen])])
    .card();
