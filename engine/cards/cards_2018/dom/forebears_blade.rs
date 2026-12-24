// Generated from the card store by `just card header`: notes go below the end marker.
//! Forebear's Blade {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +3/+0 and has vigilance and trample.
//! Whenever equipped creature dies, attach this Equipment to target creature you control.
//! Equip {3}
// End of the generated card header.
// Provisional (unread 1d55febce7a6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForebearsBlade
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 0),
                Modification::AddKeywords(Keywords::VIGILANCE.union(Keywords::TRAMPLE)),
            ],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&attach(this(), target())),
        Ability::equip(mana("{3}")),
    ])
    .card();
