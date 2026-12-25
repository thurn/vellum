// Generated from the card store by `just card header`: notes go below the end marker.
//! Graveborn Muse {2}{B}{B}
//! Creature — Zombie Spirit, 3/3
//!
//! At the beginning of your upkeep, you draw X cards and lose X life, where X is the number of
//! Zombies you control.
// End of the generated card header.
// Provisional (unread 8a5f61c36cac, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GravebornMuse
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .where_x()
            .effect(&sequence(&[
                Effect::Draw {
                    player: you(),
                    count: Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Zombie),
                        Filter::Whose(&Players::You),
                    ]))),
                },
                Effect::LoseLife {
                    player: you(),
                    amount: Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Zombie),
                        Filter::Whose(&Players::You),
                    ]))),
                },
            ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
