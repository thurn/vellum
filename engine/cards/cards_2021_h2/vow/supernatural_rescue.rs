// Generated from the card store by `just card header`: notes go below the end marker.
//! Supernatural Rescue {3}{W}
//! Enchantment — Aura
//!
//! This spell has flash as long as you control a Spirit.
//! When you cast this spell, tap up to two target creatures you don't control.
//! Enchant creature you control
//! Enchanted creature gets +1/+2.
// End of the generated card header.
// Provisional (unread 8b110eb09ef4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SupernaturalRescue
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Spirit),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::AddKeywords(Keywords::FLASH)],
        }),
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
            ))
            .effect(&Effect::Tap(target())),
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 2)],
        }),
    ])
    .card();
