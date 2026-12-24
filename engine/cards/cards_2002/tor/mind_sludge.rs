// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Sludge {4}{B}
//! Sorcery
//!
//! Target player discards a card for each Swamp you control.
// End of the generated card header.
// Provisional (unread efb40ec535c6, rulings, ui): `just set debt` says what is left to settle.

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
