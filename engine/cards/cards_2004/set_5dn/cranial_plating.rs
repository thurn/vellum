// Generated from the card store by `just card header`: notes go below the end marker.
//! Cranial Plating {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+0 for each artifact you control.
//! {B}{B}: Attach this Equipment to target creature you control.
//! Equip {1}
// End of the generated card header.
// Provisional (unread 2a6c729089ff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CranialPlating
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
        }),
        Ability::activated(Cost::mana(mana("{B}{B}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&attach(this(), target())),
        Ability::equip(mana("{1}")),
    ])
    .card();
