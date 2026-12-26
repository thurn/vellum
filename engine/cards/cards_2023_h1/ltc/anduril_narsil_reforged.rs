// Generated from the card store by `just card header`: notes go below the end marker.
//! Andúril, Narsil Reforged {2}
//! Legendary Artifact — Equipment
//!
//! Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the
//! game.)
//! Whenever equipped creature attacks, put a +1/+1 counter on each creature you control. If you
//! have the city's blessing, put two +1/+1 counters on each creature you control instead.
//! Equip {3}
// End of the generated card header.
// Provisional (unread 371ff5348eab, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AndurilNarsilReforged
    .keywords(Keywords::ASCEND)
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&if_else(
            Condition::Holds(Players::You, PlayerDesignation::CitysBlessing),
            &add_counters(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                CounterKind::PlusOne,
                2,
            ),
            &add_counters(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                CounterKind::PlusOne,
                1,
            ),
        )),
        Ability::equip(mana("{3}")),
    ])
    .card();
