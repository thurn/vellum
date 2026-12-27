// Generated from the card store by `just card header`: notes go below the end marker.
//! Call to Serve {1}{W}
//! Enchantment — Aura
//!
//! Enchant nonblack creature
//! Enchanted creature gets +1/+2, has flying, and is an Angel in addition to its other types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CallToServe
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Not(&Filter::Colors(Colors::BLACK)),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 2),
                Modification::AddKeywords(Keywords::FLYING),
                Modification::AddSubtype(Subtype::Angel),
            ],
        }),
    ])
    .card();
