// Generated from the card store by `just card header`: notes go below the end marker.
//! Subterranean Spirit {3}{R}{R}
//! Creature — Elemental Spirit, 3/3
//!
//! Protection from red
//! {T}: This creature deals 1 damage to each creature without flying.
// End of the generated card header.
// Provisional (unread e942dab5d7ed, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SubterraneanSpirit
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
        }),
        Ability::activated(Cost::TAP).effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]))),
            amount: Amount::Fixed(1),
        }),
    ])
    .card();
