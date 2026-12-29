// Generated from the card store by `just card header`: notes go below the end marker.
//! Hideous Taskmaster {6}{R}
//! Creature — Eldrazi, 7/2
//!
//! Devoid (This card has no color.)
//! When you cast this spell, for each opponent, gain control of up to one target creature that
//! player controls until end of turn. Untap those creatures. They gain trample, haste, and
//! annihilator 1 until end of turn.
//! Trample, haste, annihilator 1 (Whenever this creature attacks, defending player sacrifices a
//! permanent of their choice.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HideousTaskmaster
    .keywords(
        Keywords::DEVOID
            .union(Keywords::HASTE)
            .union(Keywords::TRAMPLE),
    )
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .target(
                &TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .for_each_opponent(),
            )
            .effect(&sequence(&[
                modify(target(), &[Modification::Control], Duration::EndOfTurn),
                Effect::Untap(target()),
                modify(
                    target(),
                    &[
                        Modification::AddKeywords(Keywords::TRAMPLE.union(Keywords::HASTE)),
                        Modification::grant(0),
                    ],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::annihilator(1),
    ])
    .grants(&[Ability::annihilator(1)])
    .card();
