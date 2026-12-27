// Generated from the card store by `just card header`: notes go below the end marker.
//! Pitfall Trap {2}{W}
//! Instant — Trap
//!
//! If exactly one creature is attacking, you may pay {W} rather than pay this spell's mana cost.
//! Destroy target attacking creature without flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PitfallTrap
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]),
        ))
        .effect(&destroy(target()))])
    .casting(&[CastingOption::alternative_if(
        &Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
            ]))),
            Comparison::Equal,
            Amount::Fixed(1),
        ),
        mana("{W}"),
        &[],
    )])
    .card();
