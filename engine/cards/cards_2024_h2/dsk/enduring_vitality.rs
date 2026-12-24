// Generated from the card store by `just card header`: notes go below the end marker.
//! Enduring Vitality {1}{G}{G}
//! Enchantment Creature — Elk Glimmer, 3/3
//!
//! Vigilance
//! Creatures you control have "{T}: Add one mana of any color."
//! When Enduring Vitality dies, if it was a creature, return it to the battlefield under its
//! owner's control. It's an enchantment. (It's not a creature.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnduringVitality
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(creature_you_control()),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        returns_as_an_enchantment(),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
