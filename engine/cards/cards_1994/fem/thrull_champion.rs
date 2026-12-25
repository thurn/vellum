// Generated from the card store by `just card header`: notes go below the end marker.
//! Thrull Champion {4}{B}
//! Creature — Thrull, 2/2
//!
//! Thrull creatures get +1/+1.
//! {T}: Gain control of target Thrull for as long as you control this creature.
// End of the generated card header.
// Provisional (unread 62a7c47000a9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThrullChampion
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Thrull),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Thrull),
            ))
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::WhileSource(SourceBound::YOU_CONTROL),
            )),
    ])
    .card();
