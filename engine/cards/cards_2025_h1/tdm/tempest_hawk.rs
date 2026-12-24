// Generated from the card store by `just card header`: notes go below the end marker.
//! Tempest Hawk {2}{W}
//! Creature — Bird, 2/2
//!
//! Flying
//! Whenever this creature deals combat damage to a player, you may search your library for a card
//! named Tempest Hawk, reveal it, put it into your hand, then shuffle.
//! A deck can have any number of cards named Tempest Hawk.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TempestHawk
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&may(
            you(),
            &search(you(), Filter::Named("Tempest Hawk"), Found::RevealToHand),
        )),
        Ability::ANY_NUMBER_IN_DECK,
    ])
    .card();
