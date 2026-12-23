// Generated from the card store by `just card header`: notes go below the end marker.
//! Araña, Heart of the Spider {1}{R}{W}
//! Legendary Creature — Spider Human Hero, 3/3
//!
//! Whenever you attack, put a +1/+1 counter on target attacking creature.
//! Whenever a modified creature you control deals combat damage to a player, exile the top card of
//! your library. You may play that card this turn. (Equipment, Auras you control, and counters are
//! modifications.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::AranaHeartOfTheSpider
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Modified,
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ])),
    ])
    .card();
