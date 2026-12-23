// Generated from the card store by `just card header`: notes go below the end marker.
//! Grave Exchange {4}{B}{B}
//! Sorcery
//!
//! Return target creature card from your graveyard to your hand. Target player sacrifices a
//! creature of their choice.
// End of the generated card header.
// Phase draft 6ea142a8f5fe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraveExchange
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::player(),
        ])
        .effect(&sequence(&[
            return_to_hand(target()),
            sacrifice_chosen(nth_target_player(1), Filter::Types(Types::CREATURE), 1),
        ]))])
    .card();
