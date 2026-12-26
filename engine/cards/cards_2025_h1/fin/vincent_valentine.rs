// Generated from the card store by `just card header`: notes go below the end marker.
//! Vincent Valentine {2}{B}{B}
//! Legendary Creature — Assassin, 2/2
//!
//! Whenever a creature an opponent controls dies, put a number of +1/+1 counters on Vincent
//! Valentine equal to that creature's power.
//! Whenever Vincent Valentine attacks, you may transform it.
//!
//! Galian Beast
//! Legendary Creature — Werewolf Beast, 3/2
//!
//! Trample, lifelink
//! When Galian Beast dies, return it to the battlefield tapped (front face up).
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = card_with_shape(
    Card::VincentValentine,
    PrintedShape::VincentValentine,
    &[
        Printed::VincentValentine.abilities(&[
            Ability::triggered(&Trigger::of(
                TriggerEvent::Dies,
                Subject::A(Filter::All(&[
                    creature(),
                    Filter::Whose(&Players::EachOpponent),
                ])),
            ))
            .effect(&Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Power(that_card()),
            }),
            whenever_attacks(&may(you(), &transform(this()))),
        ]),
        Printed::GalianBeast
            .keywords(Keywords::TRAMPLE.union(Keywords::LIFELINK))
            .abilities(&[
                Ability::triggered(&Trigger::DIES).effect(&put_onto_battlefield(&PutOnto {
                    objects: Objects::TriggeredOnIn(Zone::Graveyard),
                    under: Some(Players::You),
                    tapped: true,
                    linked: false,
                    attacking: None,
                    counters: &[],
                    changed: &[],
                    attacking_if: None,
                    counters_if: None,
                })),
            ]),
    ],
);
