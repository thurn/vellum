// Generated from the card store by `just card header`: notes go below the end marker.
//! Jeskai Runemark {2}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2.
//! Enchanted creature has flying as long as you control a red or white permanent.
// End of the generated card header.
// Provisional (unread bdfd713789d8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JeskaiRunemark
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::AnyOf(&[
                            Filter::Colors(Colors::RED),
                            Filter::Colors(Colors::WHITE),
                        ]),
                        Filter::Whose(&Players::You),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
    ])
    .card();
