// Generated from the card store by `just card header`: notes go below the end marker.
//! Claws of Valakut {1}{R}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+0 for each Mountain you control and has first strike.
// End of the generated card header.
// Provisional (unread 79f91a9420d2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClawsOfValakut
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::pt_by(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Mountain),
                        Filter::Whose(&Players::You),
                    ]))),
                    &Amount::Fixed(0),
                    PtSigns::Plus,
                ),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
        }),
    ])
    .card();
