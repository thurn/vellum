// Generated from the card store by `just card header`: notes go below the end marker.
//! Omnath, Locus of the Roil {1}{G}{U}{R}
//! Legendary Creature — Elemental, 3/3
//!
//! When Omnath enters, it deals damage to any target equal to the number of Elementals you control.
//! Landfall — Whenever a land you control enters, put a +1/+1 counter on target Elemental you
//! control. If you control eight or more lands, draw a card.
// End of the generated card header.
// Provisional (unread b8a0ce4bdf21, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::OmnathLocusOfTheRoil
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .recipient_first()
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Elemental),
                    Filter::Whose(&Players::You),
                ]))),
            }),
        Ability::triggered(&TRIGGER_0)
            .landfall()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Elemental),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                if_then(
                    Condition::Compare(
                        Amount::Count(&permanents(Filter::All(&[
                            Filter::Types(Types::LAND),
                            Filter::Whose(&Players::You),
                            Filter::InZone(Zone::Battlefield),
                        ]))),
                        Comparison::AtLeast,
                        Amount::Fixed(8),
                    ),
                    &draw(you(), 1),
                ),
            ])),
    ])
    .card();
