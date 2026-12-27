// Generated from the card store by `just card header`: notes go below the end marker.
//! Arrow Volley Trap {3}{W}{W}
//! Instant — Trap
//!
//! If four or more creatures are attacking, you may pay {1}{W} rather than pay this spell's mana
//! cost.
//! Arrow Volley Trap deals 5 damage divided as you choose among any number of target attacking
//! creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArrowVolleyTrap
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            )
            .range(0, 5),
        )
        .effect(&deal_divided(5))])
    .casting(&[CastingOption::alternative_if(
        &Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(4),
        ),
        mana("{1}{W}"),
        &[],
    )])
    .card();
