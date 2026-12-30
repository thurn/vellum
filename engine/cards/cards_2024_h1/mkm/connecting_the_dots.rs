// Generated from the card store by `just card header`: notes go below the end marker.
//! Connecting the Dots {1}{R}
//! Enchantment
//!
//! Whenever a creature you control attacks, exile the top card of your library face down. (You
//! can't look at it.)
//! {1}{R}, Discard your hand, Sacrifice this enchantment: Put all cards exiled with this
//! enchantment into their owners' hands.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConnectingTheDots
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Attacks,
            vellum_card::Subject::A(creature_you_control()),
        ))
        .effect(&Effect::Keyword(&KeywordEffect::FaceDown(
            FaceDownEffect::ExileFaceDownLinked(top_of_library(&you(), 1)),
        ))),
        Ability::activated(Cost::of(
            mana("{1}{R}"),
            &[CostPart::DiscardHand, CostPart::SACRIFICE],
        ))
        .effect(&return_to_hand(exiled_with_this())),
    ])
    .card();
