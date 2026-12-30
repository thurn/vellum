// Generated from the card store by `just card header`: notes go below the end marker.
//! Planeswalker's Fury {2}{R}
//! Enchantment
//!
//! {3}{R}: Target opponent reveals a card at random from their hand. This enchantment deals damage
//! equal to that card's mana value to that player. Activate only as a sorcery.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlaneswalkersFury
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{R}")))
        .as_a_sorcery()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            choose_at_random(hand_of(&target_player())),
            reveal(those()),
            Effect::DealDamage {
                to: Recipients::Players(target_player()),
                amount: Amount::ManaValue(those()),
            },
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();
