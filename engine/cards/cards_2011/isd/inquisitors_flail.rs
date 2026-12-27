// Generated from the card store by `just card header`: notes go below the end marker.
//! Inquisitor's Flail {2}
//! Artifact — Equipment
//!
//! If equipped creature would deal combat damage, it deals double that damage instead.
//! If another creature would deal combat damage to equipped creature, it deals double that damage
//! to equipped creature instead.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FROM_HOST: DamageMatch = DamageMatch {
    source: Filter::OneOf(&Objects::AttachedTo),
    to: None,
    combat: Some(true),
};

static TO_HOST: DamageMatch = DamageMatch {
    source: Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::OneOf(&Objects::AttachedTo)),
    ]),
    to: Some(Recipients::Permanents(Objects::AttachedTo)),
    combat: Some(true),
};

pub static CARD: CardDef = Printed::InquisitorsFlail
    .abilities(&[
        Ability::replacing(&damage_times(&FROM_HOST, 2)),
        Ability::replacing(&damage_times(&TO_HOST, 2)),
        Ability::equip(mana("{2}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
