// Generated from the card store by `just card header`: notes go below the end marker.
//! Epic Fight {2}{G}
//! Sorcery
//!
//! Choose one or both —
//! • Double target creature's power and toughness until end of turn.
//! • Target creature you control fights target creature an opponent controls.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EpicFight
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(
                &modify(
                    target(),
                    &[Modification::MultiplyPt {
                        factor: 2,
                        power: true,
                        toughness: true,
                    }],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
            Mode::new(
                &fight(target(), nth_target(1)),
                &[
                    TargetSpec::permanent(creature_you_control()),
                    TargetSpec::permanent(Filter::All(&[
                        creature(),
                        Filter::Whose(&Players::EachOpponent),
                    ])),
                ],
            ),
        ],
    ))])
    .card();
