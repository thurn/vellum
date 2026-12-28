// Generated from the card store by `just card header`: notes go below the end marker.
//! Hint of Insanity {2}{B}
//! Sorcery
//!
//! Target player reveals their hand. That player discards all nonland cards with the same name as
//! another card in their hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HintOfInsanity
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            Effect::Keyword(&KeywordEffect::DiscardSharingNames {
                player: target_player(),
                filter: nonland(),
            }),
        ]))])
    .card();
