// Generated from the card store by `just card header`: notes go below the end marker.
//! Obsidian Acolyte {1}{W}
//! Creature — Human Cleric, 1/1
//!
//! Protection from black
//! {W}: Target creature gains protection from black until end of turn.
// End of the generated card header.
// Provisional (unread ece5f5025de1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObsidianAcolyte
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::BLACK,
            ))],
        }),
        Ability::activated(Cost::mana(mana("{W}")))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddProtection(Protection::Colors(
                    Colors::BLACK,
                ))],
                Duration::EndOfTurn,
            )),
    ])
    .card();
