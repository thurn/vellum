// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanctum of Stone Fangs {1}{B}
//! Legendary Enchantment — Shrine
//!
//! At the beginning of your first main phase, each opponent loses X life and you gain X life, where
//! X is the number of Shrines you control.
// End of the generated card header.
// Provisional (unread e8b3c53547fb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SanctumOfStoneFangs
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You))
            .where_x()
            .effect(&sequence(&[
                Effect::LoseLife {
                    player: each_opponent(),
                    amount: Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Shrine),
                        Filter::Whose(&Players::You),
                    ]))),
                },
                Effect::GainLife {
                    player: you(),
                    amount: Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Shrine),
                        Filter::Whose(&Players::You),
                    ]))),
                },
            ])),
    ])
    .card();
