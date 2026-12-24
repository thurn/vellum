// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightwheel Enhancements {W}
//! Enchantment — Aura
//!
//! Enchant creature or Vehicle
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! Enchanted permanent gets +1/+1 and has vigilance.
//! Max speed — You may cast this card from your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightwheelEnhancements
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Vehicle),
        ]))),
        Ability::start_your_engines(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
        Ability::max_speed(Ability::cast_self_from(Zone::Graveyard)),
    ])
    .card();
