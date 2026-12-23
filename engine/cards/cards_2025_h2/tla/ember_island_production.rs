// Generated from the card store by `just card header`: notes go below the end marker.
//! Ember Island Production {3}{U}{U}
//! Sorcery
//!
//! Choose one —
//! • Create a token that's a copy of target creature you control, except it's not legendary and
//! it's a 4/4 Hero in addition to its other types.
//! • Create a token that's a copy of target creature an opponent controls, except it's not
//! legendary and it's a 2/2 Coward in addition to its other types.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmberIslandProduction
    .excepts(&[
        CopyException(&[
            CopyChange::WithoutSupertypes(Supertypes::LEGENDARY),
            CopyChange::PowerToughness(4, 4),
            CopyChange::AddSubtype(Subtype::Hero),
        ]),
        CopyException(&[
            CopyChange::WithoutSupertypes(Supertypes::LEGENDARY),
            CopyChange::PowerToughness(2, 2),
            CopyChange::AddSubtype(Subtype::Coward),
        ]),
    ])
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &create_copy_except(you(), target(), ExceptIx::new(0)),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )],
            ),
            Mode::new(
                &create_copy_except(you(), target(), ExceptIx::new(1)),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                )],
            ),
        ],
        spree: false,
    })])
    .card();
