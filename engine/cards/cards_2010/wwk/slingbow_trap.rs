// Generated from the card store by `just card header`: notes go below the end marker.
//! Slingbow Trap {3}{G}
//! Instant — Trap
//!
//! If a black creature with flying is attacking, you may pay {G} rather than pay this spell's mana
//! cost.
//! Destroy target attacking creature with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlingbowTrap
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&destroy(target()))])
    .casting(&[CastingOption::alternative_if(
        &Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::BLACK),
                Filter::Keywords(Keywords::FLYING),
                Filter::Attacking,
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
        mana("{G}"),
        &[],
    )])
    .card();
