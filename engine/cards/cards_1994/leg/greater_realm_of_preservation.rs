// Generated from the card store by `just card header`: notes go below the end marker.
//! Greater Realm of Preservation {1}{W}
//! Enchantment
//!
//! {1}{W}: The next time a black or red source of your choice would deal damage to you this turn,
//! prevent that damage.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BLACK_OR_RED: Filter =
    Filter::AnyOf(&[Filter::Colors(Colors::BLACK), Filter::Colors(Colors::RED)]);

pub static CARD: CardDef = Printed::GreaterRealmOfPreservation
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{W}"))).effect(
        &prevent_next_damage_from_chosen_source(Players::You, &BLACK_OR_RED),
    )])
    .card();
