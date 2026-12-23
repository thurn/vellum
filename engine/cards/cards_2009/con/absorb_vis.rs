// Generated from the card store by `just card header`: notes go below the end marker.
//! Absorb Vis {6}{B}
//! Sorcery
//!
//! Target player loses 4 life and you gain 4 life.
//! Basic landcycling {1}{B} ({1}{B}, Discard this card: Search your library for a basic land card,
//! reveal it, put it into your hand, then shuffle.)
// End of the generated card header.
// Phase draft 790a4ea524d9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbsorbVis
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                lose_life(target_player(), 4),
                gain_life(you(), 4),
            ])),
        Ability::typecycling(
            mana("{1}{B}"),
            &typecycling_search(Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Types(Types::LAND),
            ])),
        ),
    ])
    .card();
