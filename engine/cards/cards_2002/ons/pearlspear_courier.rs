// Generated from the card store by `just card header`: notes go below the end marker.
//! Pearlspear Courier {2}{W}
//! Creature — Human Soldier, 2/1
//!
//! You may choose not to untap this creature during your untap step.
//! {2}{W}, {T}: Target Soldier creature gets +2/+2 and has vigilance for as long as this creature
//! remains tapped.
// End of the generated card header.
// Provisional (unread 4cddd6a88f06, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PearlspearCourier
    .abilities(&[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Soldier),
                ]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::VIGILANCE),
                ],
                Duration::WhileSource(SourceBound::TAPPED),
            )),
    ])
    .card();
