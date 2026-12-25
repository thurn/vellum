// Generated from the card store by `just card header`: notes go below the end marker.
//! Aragorn, Company Leader {1}{G}{W}
//! Legendary Creature — Human Ranger, 3/3
//!
//! Whenever the Ring tempts you, if you chose a creature other than Aragorn as your Ring-bearer,
//! put your choice of a counter from among first strike, vigilance, deathtouch, and lifelink on
//! Aragorn.
//! Whenever you put one or more counters on Aragorn, put one of each of those kinds of counters on
//! up to one other target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::AragornCompanyLeader
    .abilities(&[
        Ability::triggered(&const { Trigger::ring_tempts(Players::You) })
            .only_if(&Condition::ChoseOtherRingBearer)
            .effect(&add_counter_of_choice(
                this(),
                &[
                    CounterKind::FirstStrike,
                    CounterKind::Vigilance,
                    CounterKind::Deathtouch,
                    CounterKind::Lifelink,
                ],
            )),
        Ability::triggered(
            &const {
                Trigger::counters_put(None, Subject::This)
                    .batched()
                    .whose(Players::You)
            },
        )
        .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()).other())
        .effect(&put_one_of_each_triggered_kind(target())),
    ])
    .card();
