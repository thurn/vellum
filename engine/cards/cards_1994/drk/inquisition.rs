// Generated from the card store by `just card header`: notes go below the end marker.
//! Inquisition {2}{B}
//! Sorcery
//!
//! Target player reveals their hand. Inquisition deals damage to that player equal to the number of
//! white cards in their hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Inquisition
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            Effect::DealDamage {
                to: Recipients::Players(target_player()),
                amount: Amount::Count(&cards_in(
                    Zone::Hand,
                    &target_player(),
                    Filter::Colors(Colors::WHITE),
                )),
            },
        ]))])
    .card();
