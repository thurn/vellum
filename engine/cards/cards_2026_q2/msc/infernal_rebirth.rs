// Generated from the card store by `just card header`: notes go below the end marker.
//! Infernal Rebirth {3}{B}
//! Instant
//!
//! Return one or two target creature cards from your graveyard to your hand.
//! Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal
//! it, put it into your hand, then shuffle.)
// End of the generated card header.
// Phase draft be0eb357b840: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfernalRebirth
    .abilities(&[
        Ability::spell()
            .target(
                &TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .range(1, 2),
            )
            .effect(&return_to_hand(target())),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Types(Types::LAND),
            ])),
        ),
    ])
    .card();
