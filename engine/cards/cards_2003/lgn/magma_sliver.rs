// Generated from the card store by `just card header`: notes go below the end marker.
//! Magma Sliver {3}{R}
//! Creature — Sliver, 3/3
//!
//! All Slivers have "{T}: Target Sliver creature gets +X/+0 until end of turn, where X is the
//! number of Slivers on the battlefield."
// End of the generated card header.
// Provisional (unread 56c8212462db, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagmaSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Subtype(Subtype::Sliver)),
        condition: None,
        modifications: &[Modification::grant(0)],
    })
    .where_x()])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Sliver),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(
                &Amount::Count(&permanents(Filter::Subtype(Subtype::Sliver))),
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
