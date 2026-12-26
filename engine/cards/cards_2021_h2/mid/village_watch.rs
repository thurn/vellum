// Generated from the card store by `just card header`: notes go below the end marker.
//! Village Watch {4}{R}
//! Creature — Human Werewolf, 4/3
//!
//! Haste
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Village Reavers
//! Creature — Werewolf, 5/4
//!
//! Wolves and Werewolves you control have haste.
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.
// Provisional (unread b28742d2b118, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::VillageWatch,
    PrintedShape::VillageWatch,
    &[
        Printed::VillageWatch
            .keywords(Keywords::HASTE)
            .abilities(&[Ability::daybound()]),
        Printed::VillageReavers.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: permanents(Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Wolf),
                        Filter::Subtype(Subtype::Werewolf),
                    ]),
                    Filter::Whose(&Players::You),
                ])),
                condition: None,
                modifications: &[Modification::AddKeywords(Keywords::HASTE)],
            }),
            Ability::nightbound(),
        ]),
    ],
);
