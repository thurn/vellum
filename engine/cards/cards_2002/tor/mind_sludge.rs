// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Sludge {4}{B}
//! Sorcery
//!
//! Target player discards a card for each Swamp you control.
// End of the generated card header.
// Phase draft efb40ec535c6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindSludge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&Effect::Discard {
            player: target_player(),
            count: Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Swamp),
                Filter::Whose(&Players::You),
            ]))),
        })])
    .card();
