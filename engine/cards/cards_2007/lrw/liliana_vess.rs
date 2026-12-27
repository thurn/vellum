// Generated from the card store by `just card header`: notes go below the end marker.
//! Liliana Vess {3}{B}{B}
//! Legendary Planeswalker — Liliana, loyalty 5
//!
//! +1: Target player discards a card.
//! −2: Search your library for a card, then shuffle and put that card on top.
//! −8: Put all creature cards from all graveyards onto the battlefield under your control.
// End of the generated card header.
// Provisional (unread 161e5302e6c1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LilianaVess
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 1)),
        Ability::activated(Cost::loyalty(-2)).effect(&search(
            you(),
            Filter::Any,
            Found::OnTopAfterShuffle,
        )),
        Ability::activated(Cost::loyalty(-8)).effect(&put_onto_battlefield(
            &onto_battlefield_under(
                Objects::All {
                    zone: Zone::Graveyard,
                    filter: Filter::Types(Types::CREATURE),
                },
                you(),
            ),
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
