// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghastly Death Tyrant {4}{B}{B}
//! Creature — Beholder Skeleton, 6/5
//!
//! When this creature enters, choose one —
//! • Disintegration Ray — Destroy target enchantment an opponent controls. You lose life equal to
//! its mana value.
//! • Death Ray — Creatures you control gain deathtouch until end of turn.
// End of the generated card header.
// Provisional (unread 4d62a1492987, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhastlyDeathTyrant
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &sequence(&[
                    destroy(target()),
                    Effect::LoseLife {
                        player: you(),
                        amount: Amount::ManaValue(target()),
                    },
                ]),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::ENCHANTMENT),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                )],
            )
            .costed(ManaCost::NONE, Some("Disintegration Ray")),
            Mode::new(
                &modify(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                    &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                    Duration::EndOfTurn,
                ),
                &[],
            )
            .costed(ManaCost::NONE, Some("Death Ray")),
        ])),
    ])
    .wordings(&[Wording::of(0)
        .says_you_at(&[1])
        .joined(&[Join::Stop])
        .refers(&[(1, Reference::It)])])
    .card();
