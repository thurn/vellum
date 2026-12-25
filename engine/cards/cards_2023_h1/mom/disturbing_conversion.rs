// Generated from the card store by `just card header`: notes go below the end marker.
//! Disturbing Conversion {1}{U}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! When this Aura enters, each player mills two cards.
//! Enchanted creature gets -X/-0, where X is the number of cards in its controller's graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DisturbingConversion
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&mill(each_player(), 2)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&graveyard_of(&controller_of(Objects::AttachedTo))),
                &Amount::Fixed(0),
                PtSigns::Minus,
            )],
        })
        .where_x(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
