// Generated from the card store by `just card header`: notes go below the end marker.
//! Firewake Sliver {1}{R}{G}
//! Creature — Sliver, 1/1
//!
//! All Sliver creatures have haste.
//! All Slivers have "{1}, Sacrifice this permanent: Target Sliver creature gets +2/+2 until end of
//! turn."
// End of the generated card header.
// Provisional (unread 710c116fed22, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FirewakeSliver
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Sliver),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Subtype(Subtype::Sliver)),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Sliver),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
