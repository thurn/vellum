// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon Grip {2}{R}
//! Enchantment — Aura
//!
//! Ferocious — If you control a creature with power 4 or greater, you may cast this spell as though
//! it had flash. (You may cast it any time you could cast an instant.)
//! Enchant creature
//! Enchanted creature gets +2/+0 and has first strike.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonGrip
    .flash_if(&Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            creature(),
            yours(),
            Filter::InZone(Zone::Battlefield),
            power_at_least(4),
        ]))),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ))
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
        }),
    ])
    .card();
