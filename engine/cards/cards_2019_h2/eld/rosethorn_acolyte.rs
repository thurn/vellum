// Generated from the card store by `just card header`: notes go below the end marker.
//! Rosethorn Acolyte {2}{G}
//! Creature — Elf Druid, 2/3
//!
//! {T}: Add one mana of any color.
//!
//! Seasonal Ritual {G}
//! Sorcery — Adventure
//!
//! Add one mana of any color. (Then exile this card. You may cast the creature later from exile.)
// End of the generated card header.
// Provisional (unread 4300e4f5aba6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::RosethornAcolyte,
    PrintedShape::RosethornAcolyte,
    &[
        Printed::RosethornAcolyte.abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))]),
        Printed::SeasonalRitual
            .abilities(&[Ability::spell().effect(&add_mana_of_one_color(you(), Amount::Fixed(1)))]),
    ],
);
