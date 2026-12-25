// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghosthelm Courier {2}{U}
//! Creature — Human Wizard, 2/1
//!
//! You may choose not to untap this creature during your untap step.
//! {2}{U}, {T}: Target Wizard creature gets +2/+2 and has shroud for as long as this creature
//! remains tapped. (It can't be the target of spells or abilities.)
// End of the generated card header.
// Provisional (unread f5a661d99c58, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhosthelmCourier
    .abilities(&[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::activated(Cost::of(mana("{2}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Wizard),
                ]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::SHROUD),
                ],
                Duration::WhileSource(SourceBound::TAPPED),
            )),
    ])
    .card();
