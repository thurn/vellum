// Generated from the card store by `just card header`: notes go below the end marker.
//! Funeral Room {2}{B}
//! Enchantment — Room
//!
//! Whenever a creature you control dies, each opponent loses 1 life and you gain 1 life.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
//!
//! Awakening Hall {6}{B}{B}
//! Enchantment — Room
//!
//! When you unlock this door, return all creature cards from your graveyard to the battlefield.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = room(&doors(
    Card::FuneralRoomAwakeningHall,
    &halves(
        Printed::FuneralRoom.abilities(&[Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            vellum_card::Subject::A(Filter::All(&[creature(), yours()])),
        ))
        .effect(&sequence(&[
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
        ]))]),
        Printed::AwakeningHall.abilities(&[when_unlocked(&put_onto_battlefield(&PutOnto {
            objects: cards_in(Zone::Graveyard, &Players::You, creature()),
            under: None,
            tapped: false,
            linked: false,
            attacking: None,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        }))]),
    ),
));
