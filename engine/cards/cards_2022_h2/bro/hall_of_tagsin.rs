// Generated from the card store by `just card header`: notes go below the end marker.
//! Hall of Tagsin
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}: Add one mana of any color.
//! {4}, {T}: Create a tapped Powerstone token. (It's an artifact with "{T}: Add {C}. This mana
//! can't be spent to cast a nonartifact spell.")
// End of the generated card header.
// Provisional (unread 349a4490beca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::POWERSTONE;

pub static CARD: CardDef =
    Printed::HallOfTagsin
        .abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
            Ability::mana(
                Cost::of(mana("{1}"), &[CostPart::TAP]),
                ManaSet::any_color(1),
            ),
            Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
                .effect(&create_tapped_tokens(you(), &POWERSTONE, 1)),
        ])
        .card()
        .creating(&[&POWERSTONE]);
