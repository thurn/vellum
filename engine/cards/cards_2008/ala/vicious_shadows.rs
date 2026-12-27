// Generated from the card store by `just card header`: notes go below the end marker.
//! Vicious Shadows {6}{R}
//! Enchantment
//!
//! Whenever a creature dies, you may have this enchantment deal damage to target player equal to
//! the number of cards in that player's hand.
// End of the generated card header.
// Provisional (unread 24e9fefe000b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViciousShadows
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .recipient_first()
    .target(&TargetSpec::player())
    .effect(&may(
        you(),
        &Effect::DealDamage {
            to: Recipients::Players(target_player()),
            amount: Amount::Count(&hand_of(&target_player())),
        },
    ))])
    .card();
