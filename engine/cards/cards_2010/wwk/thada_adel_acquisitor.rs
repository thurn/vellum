// Generated from the card store by `just card header`: notes go below the end marker.
//! Thada Adel, Acquisitor {1}{U}{U}
//! Legendary Creature — Merfolk Rogue, 2/2
//!
//! Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
//! Whenever Thada Adel deals combat damage to a player, search that player's library for an
//! artifact card and exile it. Then that player shuffles. Until end of turn, you may play that
//! card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThadaAdelAcquisitor
    .keywords(Keywords::ISLANDWALK)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            Effect::SearchZones {
                searcher: Players::You,
                owner: &Players::ThatPlayer,
                zones: &[Zone::Library],
                filter: Filter::Types(Types::ARTIFACT),
                count: Amount::Fixed(1),
                found: Found::Exile,
                either: false,
            },
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played(),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And, Join::StopThen])
        .refers(&[(0, Reference::It)])])
    .card();
