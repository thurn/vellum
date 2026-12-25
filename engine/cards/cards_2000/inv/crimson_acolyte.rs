// Generated from the card store by `just card header`: notes go below the end marker.
//! Crimson Acolyte {1}{W}
//! Creature — Human Cleric, 1/1
//!
//! Protection from red
//! {W}: Target creature gains protection from red until end of turn.
// End of the generated card header.
// Provisional (unread 2ed0d6be72f7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrimsonAcolyte
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
        }),
        Ability::activated(Cost::mana(mana("{W}")))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddProtection(Protection::Colors(Colors::RED))],
                Duration::EndOfTurn,
            )),
    ])
    .card();
