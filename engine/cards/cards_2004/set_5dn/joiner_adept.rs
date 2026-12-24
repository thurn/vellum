// Generated from the card store by `just card header`: notes go below the end marker.
//! Joiner Adept {1}{G}
//! Creature — Elf Druid, 2/1
//!
//! Lands you control have "{T}: Add one mana of any color."
// End of the generated card header.
// Provisional (unread e008fede3160, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JoinerAdept
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
