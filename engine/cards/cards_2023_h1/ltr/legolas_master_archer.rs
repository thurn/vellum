// Generated from the card store by `just card header`: notes go below the end marker.
//! Legolas, Master Archer {1}{G}{G}
//! Legendary Creature — Elf Archer, 1/4
//!
//! Reach
//! Whenever you cast a spell that targets Legolas, put a +1/+1 counter on Legolas.
//! Whenever you cast a spell that targets a creature you don't control, Legolas deals damage equal
//! to its power to up to one target creature.
// End of the generated card header.
// Provisional (unread b50a24aad923, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::LegolasMasterArcher
        .keywords(Keywords::REACH)
        .abilities(&[
            Ability::triggered(&Trigger::casts(Players::You, targets_this()))
                .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
            Ability::triggered(&Trigger::casts(
                Players::You,
                Filter::Targets {
                    what: &Recipients::Permanents(Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Not(&Filter::Whose(&Players::You)),
                        ]),
                    }),
                    only: false,
                },
            ))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Power(Objects::This),
            }),
        ])
        .card();
