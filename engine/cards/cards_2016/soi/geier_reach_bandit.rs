// Generated from the card store by `just card header`: notes go below the end marker.
//! Geier Reach Bandit {2}{R}
//! Creature — Human Rogue Werewolf, 3/2
//!
//! Haste
//! At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
//!
//! Vildin-Pack Alpha
//! Creature — Werewolf, 4/3
//!
//! Whenever a Werewolf you control enters, you may transform it.
//! At the beginning of each upkeep, if a player cast two or more spells last turn, transform this
//! creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::GeierReachBandit,
    PrintedShape::GeierReachBandit,
    &[
        Printed::GeierReachBandit
            .keywords(Keywords::HASTE)
            .abilities(&[werewolf_front()]),
        Printed::VildinPackAlpha.abilities(&[
            Ability::triggered(&Trigger::of(
                TriggerEvent::Enters,
                vellum_card::Subject::A(Filter::All(&[
                    Filter::Subtype(Subtype::Werewolf),
                    yours(),
                ])),
            ))
            .effect(&may(you(), &transform(Objects::TriggeredOn))),
            werewolf_back(),
        ]),
    ],
);
