// Generated from the card store by `just card header`: notes go below the end marker.
//! Strength of the Harvest {2}{G/W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 for each creature and/or enchantment you control.
//!
//! Haven of the Harvest
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G} or {W}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The creatures and enchantments you control, one that is both counted once.
const HARVEST: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::AnyOf(&[creature(), Filter::Types(Types::ENCHANTMENT)]),
    yours(),
])));

pub static CARD: CardDef = card_with_shape(
    Card::StrengthOfTheHarvest,
    PrintedShape::StrengthOfTheHarvest,
    &[
        Printed::StrengthOfTheHarvest.abilities(&[
            Ability::spell().target(&TargetSpec::creature()),
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[Modification::plus_pt_by(&HARVEST, &HARVEST)],
            }),
        ]),
        Printed::HavenOfTheHarvest.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet {
                colors: 0b01_0001,
                amount: 1,
            }),
        ]),
    ],
);
