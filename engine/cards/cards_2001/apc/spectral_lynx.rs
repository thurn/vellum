// Generated from the card store by `just card header`: notes go below the end marker.
//! Spectral Lynx {1}{W}
//! Creature — Cat Spirit, 2/1
//!
//! Protection from green
//! {B}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread d4a9b5902088, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpectralLynx
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::GREEN,
            ))],
        }),
        Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this())),
    ])
    .card();
