// Generated from the card store by `just card header`: notes go below the end marker.
//! Senu, Keen-Eyed Protector {1}{W}
//! Legendary Creature — Bird Scout, 2/1
//!
//! Flying, vigilance
//! {T}, Exile Senu: You gain 2 life and scry 2.
//! When a legendary creature you control attacks and isn't blocked, if this card is exiled, put it
//! onto the battlefield attacking.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Defenders;

pub static CARD: CardDef = Printed::SenuKeenEyedProtector
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::EXILE]))
            .effect(&sequence(&[gain_life(you(), 2), scry(you(), 2)])),
        Ability::triggered(&Trigger::of(
            TriggerEvent::AttacksAndIsntBlocked,
            vellum_card::Subject::A(Filter::All(&[
                creature(),
                Filter::Supertypes(Supertypes::LEGENDARY),
                yours(),
            ])),
        ))
        .in_zones(ZoneSet::of(Zone::Exile))
        .effect(&put_onto_battlefield(&PutOnto {
            objects: this(),
            under: Some(Players::You),
            tapped: false,
            linked: false,
            attacking: Some(Attacking::Players(Defenders::EachOpponent)),
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        })),
    ])
    .card();
