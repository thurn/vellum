// Generated from the card store by `just card header`: notes go below the end marker.
//! Warehouse Thief {3}{R}
//! Creature — Tiefling Rogue, 4/2
//!
//! {2}, {T}, Sacrifice an artifact or creature: Exile the top card of your library. Until the end
//! of your next turn, you may play that card.
// End of the generated card header.
// Phase draft 8163a926365e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarehouseThief
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice(Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ])),
        ],
    ))
    .effect(&sequence(&[
        exile(top_of_library(&you(), 1)),
        permit_cast(
            you(),
            those(),
            Duration::EndOfYourNextTurn,
            CastTerms::PLAIN.played(),
        ),
    ]))])
    .card();
