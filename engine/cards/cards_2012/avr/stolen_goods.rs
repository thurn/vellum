// Generated from the card store by `just card header`: notes go below the end marker.
//! Stolen Goods {3}{U}
//! Sorcery
//!
//! Target opponent exiles cards from the top of their library until they exile a nonland card.
//! Until end of turn, you may cast that card without paying its mana cost.
// End of the generated card header.
// Provisional (unread 663837035eef, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StolenGoods
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&Effect::ExileUntil {
            player: target_player(),
            matching: ExileMatch::Card {
                filter: Filter::Not(&Filter::Types(Types::LAND)),
                below: None,
            },
            when_found: &permit_cast(you(), those(), Duration::EndOfTurn, CastTerms::PLAIN.free()),
        })])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Card)),
        (2, Reference::It),
    ])])
    .card();
