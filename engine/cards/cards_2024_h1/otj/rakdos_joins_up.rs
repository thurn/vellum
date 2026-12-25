// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakdos Joins Up {3}{B}{R}
//! Legendary Enchantment
//!
//! When Rakdos Joins Up enters, return target creature card from your graveyard to the battlefield
//! with two additional +1/+1 counters on it.
//! Whenever a legendary creature you control dies, Rakdos Joins Up deals damage equal to that
//! creature's power to target opponent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Supertypes(Supertypes::LEGENDARY),
    ])),
);

pub static CARD: CardDef = Printed::RakdosJoinsUp
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&put_onto_battlefield(&PutOnto {
                objects: target(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[(CounterKind::PlusOne, Amount::Fixed(2))],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            })),
        Ability::triggered(&TRIGGER_0)
            .target(&TargetSpec::opponent())
            .effect(&Effect::DealDamage {
                to: Recipients::Players(target_player()),
                amount: Amount::Power(Objects::TriggeredOn),
            }),
    ])
    .card();
