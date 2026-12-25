// Generated from the card store by `just card header`: notes go below the end marker.
//! Go Ninja Go {R}{W}
//! Sorcery
//!
//! Choose one or both —
//! • Exile target creature you control, then return it to the battlefield under its owner's
//! control.
//! • Go Ninja Go deals damage equal to the greatest power among creatures you control to target
//! creature an opponent controls.
// End of the generated card header.
// Provisional (unread 7c6cfecccc9b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoNinjaGo
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(
                &sequence(&[
                    exile(target()),
                    put_onto_battlefield(&onto_battlefield(those())),
                ]),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )],
            ),
            Mode::new(
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Greatest(
                        Stat::Power,
                        &permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ])),
                    ),
                },
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                )],
            ),
        ],
    ))])
    .card();
