// Generated from the card store by `just card header`: notes go below the end marker.
//! Swooping Pteranodon {3}{R}{W}
//! Creature — Dinosaur, 3/3
//!
//! Flying, haste
//! Whenever this creature or another Dinosaur you control with flying enters, gain control of
//! target creature an opponent controls until end of turn. Untap that creature. It gains flying and
//! haste until end of turn. At the beginning of the next end step, target land deals 3 damage to
//! that creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARRIVES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Dinosaur),
        Filter::Keywords(Keywords::FLYING),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SwoopingPteranodon
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(&ARRIVES)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&sequence(&[
                modify(target(), &[Modification::Control], Duration::EndOfTurn),
                Effect::Untap(target()),
                modify(
                    target(),
                    &[Modification::AddKeywords(
                        Keywords::FLYING.union(Keywords::HASTE),
                    )],
                    Duration::EndOfTurn,
                ),
                delay_with(1, target()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&damage_from(
                target(),
                &Recipients::Permanents(carried_object()),
                Amount::Fixed(3),
            )),
    ])
    .card();
