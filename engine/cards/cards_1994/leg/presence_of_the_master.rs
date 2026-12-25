// Generated from the card store by `just card header`: notes go below the end marker.
//! Presence of the Master {3}{W}
//! Enchantment
//!
//! Whenever a player casts an enchantment spell, counter it.
// End of the generated card header.
// Provisional (unread ea8d1c6905bc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PresenceOfTheMaster
    .abilities(&[Ability::triggered(&Trigger::casts(
        each_player(),
        Filter::Types(Types::ENCHANTMENT),
    ))
    .effect(&counter(Objects::TriggeredOn))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
