// Generated from the card store by `just card header`: notes go below the end marker.
//! Downhill Charge {2}{R}
//! Instant
//!
//! You may sacrifice a Mountain rather than pay this spell's mana cost.
//! Target creature gets +X/+0 until end of turn, where X is the number of Mountains you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DownhillCharge
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Mountain),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Alternative {
        condition: None,
        cost: ManaCost::NONE,
        parts: &[CostPart::sacrifice(Filter::Subtype(Subtype::Mountain))],
    }])
    .card();
