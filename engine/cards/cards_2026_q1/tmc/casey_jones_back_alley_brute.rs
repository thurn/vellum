// Generated from the card store by `just card header`: notes go below the end marker.
//! Casey Jones, Back Alley Brute {3}{R}
//! Legendary Creature — Human Berserker, 4/2
//!
//! Menace
//! Whenever Casey Jones attacks, put a +1/+1 counter on target attacking creature.
//! Whenever you put one or more +1/+1 counters on a creature you control, Casey Jones deals that
//! much damage to target opponent.
// End of the generated card header.
// Provisional (unread 556e7160b2e5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::counters_put(
    Some(CounterKind::PlusOne),
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
)
.batched()
.whose(Players::You);

pub static CARD: CardDef = Printed::CaseyJonesBackAlleyBrute
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::triggered(&TRIGGER_0)
            .target(&TargetSpec::opponent())
            .effect(&Effect::DealDamage {
                to: Recipients::Players(target_player()),
                amount: Amount::Carried,
            }),
    ])
    .card();
