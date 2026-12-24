// Generated from the card store by `just card header`: notes go below the end marker.
//! Putrefaction {4}{B}
//! Enchantment
//!
//! Whenever a player casts a green or white spell, that player discards a card.
// End of the generated card header.
// Provisional (unread f8b622ccf1d8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    each_player(),
    const { Filter::AnyOf(&[Filter::Colors(Colors::GREEN), Filter::Colors(Colors::WHITE)]) },
);

pub static CARD: CardDef = Printed::Putrefaction
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&discard(that_player(), 1))])
    .card();
