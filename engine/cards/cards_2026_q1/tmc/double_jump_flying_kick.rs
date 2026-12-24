// Generated from the card store by `just card header`: notes go below the end marker.
//! Double Jump {1}{U}
//! Instant
//!
//! Put a flying counter on target creature you control. Until end of turn, it has base power and
//! toughness 5/5.
//! Fuse (You may cast one or both halves of this card from your hand.)
//!
//! Flying Kick {1}{R}
//! Instant
//!
//! Target creature you control deals damage equal to its power to target creature an opponent
//! controls.
//! Fuse (You may cast one or both halves of this card from your hand.)
// End of the generated card header.
// Provisional (unread bf6b455ac219, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::DoubleJumpFlyingKick,
    PrintedShape::DoubleJump,
    &[
        Printed::DoubleJump.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::Flying, 1),
                modify(
                    target(),
                    &[Modification::SetBasePt(
                        &Amount::Fixed(5),
                        &Amount::Fixed(5),
                    )],
                    Duration::EndOfTurn,
                ),
            ]))]),
        Printed::FlyingKick.abilities(&[Ability::spell()
            .targeting(&[
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ),
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                ),
            ])
            .effect(&damage_from(
                target(),
                &Recipients::Permanents(nth_target(1)),
                Amount::Power(target()),
            ))]),
        Face::fused(
            Card::DoubleJumpFlyingKick,
            &Printed::DoubleJump.abilities(&[Ability::spell()
                .target(&TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ))
                .effect(&sequence(&[
                    add_counters(target(), CounterKind::Flying, 1),
                    modify(
                        target(),
                        &[Modification::SetBasePt(
                            &Amount::Fixed(5),
                            &Amount::Fixed(5),
                        )],
                        Duration::EndOfTurn,
                    ),
                ]))]),
            &Printed::FlyingKick.abilities(&[Ability::spell()
                .targeting(&[
                    TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]),
                    ),
                    TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::EachOpponent),
                        ]),
                    ),
                ])
                .effect(&damage_from(
                    target(),
                    &Recipients::Permanents(nth_target(1)),
                    Amount::Power(target()),
                ))]),
            &[Ability::spell()
                .targeting(&[
                    TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]),
                    ),
                    TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]),
                    ),
                    TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::EachOpponent),
                        ]),
                    ),
                ])
                .effect(&sequence(&[
                    add_counters(target(), CounterKind::Flying, 1),
                    modify(
                        target(),
                        &[Modification::SetBasePt(
                            &Amount::Fixed(5),
                            &Amount::Fixed(5),
                        )],
                        Duration::EndOfTurn,
                    ),
                    damage_from(
                        nth_target(1),
                        &Recipients::Permanents(nth_target(2)),
                        Amount::Power(nth_target(1)),
                    ),
                ]))],
        ),
    ],
);
