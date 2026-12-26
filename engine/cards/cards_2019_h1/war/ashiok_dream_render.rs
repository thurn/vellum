// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashiok, Dream Render {1}{U/B}{U/B}
//! Legendary Planeswalker — Ashiok, loyalty 5
//!
//! Spells and abilities your opponents control can't cause their controller to search their
//! library.
//! −1: Target player mills four cards. Then exile each opponent's graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshiokDreamRender
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::CantSearchLibraryByOpponents,
            when: When::Never,
        }),
        Ability::activated(Cost::loyalty(-1))
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                mill(target_player(), 4),
                exile(graveyard_of(&Players::EachOpponent)),
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::StopThen])])
    .card();
