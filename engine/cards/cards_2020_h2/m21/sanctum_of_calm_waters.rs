// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanctum of Calm Waters {3}{U}
//! Legendary Enchantment — Shrine
//!
//! At the beginning of your first main phase, you may draw X cards, where X is the number of
//! Shrines you control. If you do, discard a card.
// End of the generated card header.
// Provisional (unread 7f091a8db474, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SanctumOfCalmWaters
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You))
            .where_x()
            .effect(&sequence(&[
                may(
                    you(),
                    &Effect::Draw {
                        player: you(),
                        count: Amount::Count(&permanents(Filter::All(&[
                            Filter::Subtype(Subtype::Shrine),
                            Filter::Whose(&Players::You),
                        ]))),
                    },
                ),
                if_then(Condition::Did, &discard(you(), 1)),
            ])),
    ])
    .card();
