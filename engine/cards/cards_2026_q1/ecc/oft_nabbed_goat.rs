// Generated from the card store by `just card header`: notes go below the end marker.
//! Oft-Nabbed Goat {1}{B}
//! Creature — Goat, 0/5
//!
//! {1}: Draw a card. Gain control of this creature and put a -1/-1 counter on it. Only your
//! opponents may activate this ability and only as a sorcery.
//! When this creature dies, if it had one or more -1/-1 counters on it, its owner draws that many
//! cards and each other player loses that much life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "That many" and "that much": the -1/-1 counters it had as it died.
const COUNTERS: Amount = Amount::Counters(Objects::TriggeredOn, CounterKind::MinusOne);

pub static CARD: CardDef = Printed::OftNabbedGoat
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}")))
            .effect(&sequence(&[
                draw(you(), 1),
                modify(this(), &[Modification::Control], Duration::Indefinite),
                add_counters(this(), CounterKind::MinusOne, 1),
            ]))
            .as_a_sorcery()
            .opponents_only(),
        Ability::triggered(&Trigger::DIES)
            .only_if(&Condition::Is(
                Objects::TriggeredOn,
                with_counter(CounterKind::MinusOne),
            ))
            .effect(&sequence(&[
                Effect::Draw {
                    player: Players::OwnerOf(Objects::TriggeredOn),
                    count: COUNTERS,
                },
                Effect::LoseLife {
                    player: Players::EachOther(&Players::OwnerOf(Objects::TriggeredOn)),
                    amount: COUNTERS,
                },
            ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::And])
        .refers(&[(1, Reference::It)])])
    .card();
