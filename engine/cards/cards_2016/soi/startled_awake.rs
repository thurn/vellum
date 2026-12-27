// Generated from the card store by `just card header`: notes go below the end marker.
//! Startled Awake {2}{U}{U}
//! Sorcery
//!
//! Target opponent mills thirteen cards.
//! {3}{U}{U}: Put this card from your graveyard onto the battlefield transformed. Activate only as
//! a sorcery.
//!
//! Persistent Nightmare
//! Creature — Nightmare, 1/1
//!
//! Skulk (This creature can't be blocked by creatures with greater power.)
//! When this creature deals combat damage to a player, return it to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::StartledAwake,
    PrintedShape::StartledAwake,
    &[
        Printed::StartledAwake.abilities(&[
            Ability::spell()
                .target(&TargetSpec::opponent())
                .effect(&mill(target_player(), 13)),
            Ability::activated(Cost::mana(mana("{3}{U}{U}")))
                .as_a_sorcery()
                .in_graveyard()
                .effect(&return_transformed(this())),
        ]),
        Printed::PersistentNightmare
            .keywords(Keywords::SKULK)
            .abilities(&[
                Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
                    .effect(&return_to_hand(this())),
            ]),
    ],
);
