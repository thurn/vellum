// Generated from the card store by `just card header`: notes go below the end marker.
//! Laquatus's Creativity {4}{U}
//! Sorcery
//!
//! Target player draws cards equal to the number of cards in their hand, then discards that many
//! cards.
// End of the generated card header.
// Provisional (unread 4c14e00b79c4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LaquatussCreativity
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            Effect::Draw {
                player: target_player(),
                count: Amount::Count(&hand_of(&target_player())),
            },
            Effect::Discard {
                player: target_player(),
                count: Amount::ThatMany,
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
