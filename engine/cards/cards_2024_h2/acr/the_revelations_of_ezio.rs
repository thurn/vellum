// Generated from the card store by `just card header`: notes go below the end marker.
//! The Revelations of Ezio {2}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Destroy target tapped creature an opponent controls.
//! II — Whenever an Assassin you control attacks this turn, put a +1/+1 counter on it.
//! III — Return target Assassin creature card from your graveyard to the battlefield with an
//! additional +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread 6141bd9b21d6, proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Assassin),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TheRevelationsOfEzio
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                    Filter::Tapped,
                ]),
            ))
            .effect(&destroy(target())),
        Ability::chapter(2).effect(&grant_trigger(3)),
        Ability::chapter(3)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Assassin),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&put_onto_battlefield(&PutOnto {
                objects: target(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[(CounterKind::PlusOne, Amount::Fixed(1))],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            })),
        Ability::triggered(&TRIGGER_0.until(Duration::EndOfTurn)).effect(&add_counters(
            that_card(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
