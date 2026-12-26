// Generated from the card store by `just card header`: notes go below the end marker.
//! Base Camp
//! Land
//!
//! This land enters tapped.
//! {T}: Add {C}.
//! {T}: Add one mana of any color. Spend this mana only to cast a Cleric, Rogue, Warrior, or Wizard
//! spell or to activate an ability of a Cleric, Rogue, Warrior, or Wizard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BaseCamp
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&ManaRestriction {
            cast: Filter::AnyOf(&[
                Filter::Subtype(Subtype::Cleric),
                Filter::Subtype(Subtype::Rogue),
                Filter::Subtype(Subtype::Warrior),
                Filter::Subtype(Subtype::Wizard),
            ]),
            from: ZoneSet::ALL,
            also: AlsoPays::AbilitiesOf(&Filter::AnyOf(&[
                Filter::Subtype(Subtype::Cleric),
                Filter::Subtype(Subtype::Rogue),
                Filter::Subtype(Subtype::Warrior),
                Filter::Subtype(Subtype::Wizard),
            ])),
            rider: None,
        }),
    ])
    .card();
