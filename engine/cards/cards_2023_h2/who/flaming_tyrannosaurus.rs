// Generated from the card store by `just card header`: notes go below the end marker.
//! Flaming Tyrannosaurus {5}{R}{R}
//! Creature — Dinosaur, 5/5
//!
//! Menace
//! Paradox — Whenever you cast a spell from anywhere other than your hand, this creature deals 3
//! damage to any target. Then put a +1/+1 counter on this creature.
//! When this creature dies, it deals damage equal to its power to each opponent.
// End of the generated card header.
// Provisional (unread 996f3eda8701, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlamingTyrannosaurus
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&const { Trigger::casts_outside_hand(Players::You, Filter::Any) })
            .joined(&[vellum_card::Join::StopThen])
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                deal_damage_to_any_target(3),
                add_counters(this(), CounterKind::PlusOne, 1),
            ])),
        Ability::triggered(&Trigger::DIES).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Power(Objects::This),
        }),
    ])
    .flavor_words(&[FlavorWord::new(0, "Paradox")])
    .card();
