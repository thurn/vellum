// Generated from the card store by `just card header`: notes go below the end marker.
//! Frightshroud Courier {2}{B}
//! Creature — Zombie, 2/1
//!
//! You may choose not to untap this creature during your untap step.
//! {2}{B}, {T}: Target Zombie creature gets +2/+2 and has fear for as long as this creature remains
//! tapped. (It can't be blocked except by artifact creatures and/or black creatures.)
// End of the generated card header.
// Provisional (unread c337c3129ca6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrightshroudCourier
    .abilities(&[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Zombie),
                ]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::FEAR),
                ],
                Duration::WhileSource(SourceBound::TAPPED),
            )),
    ])
    .card();
