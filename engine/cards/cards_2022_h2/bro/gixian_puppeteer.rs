// Generated from the card store by `just card header`: notes go below the end marker.
//! Gixian Puppeteer {3}{B}
//! Creature — Phyrexian Warlock, 4/3
//!
//! Whenever you draw your second card each turn, each opponent loses 2 life and you gain 2 life.
//! When this creature dies, return another target creature card with mana value 3 or less from your
//! graveyard to the battlefield.
// End of the generated card header.
// Provisional (unread 5dc140271ae6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GixianPuppeteer
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
            .joined(&[vellum_card::Join::And])
            .effect(&sequence(&[
                lose_life(each_opponent(), 2),
                gain_life(you(), 2),
            ])),
        Ability::triggered(&Trigger::DIES)
            .target(
                &TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        mana_value_at_most(3),
                    ]),
                )
                .other(),
            )
            .effect(&return_to_battlefield(target())),
    ])
    .card();
