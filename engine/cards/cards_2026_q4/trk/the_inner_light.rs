// Generated from the card store by `just card header`: notes go below the end marker.
//! The Inner Light {3}{G}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Return target green or white creature card from your graveyard to the battlefield.
//! II — Choose target creature. Whenever it deals combat damage to a player this turn, you draw
//! that many cards.
//! III — You gain life equal to the greatest power among creatures you control. Create a Treasure
//! token.
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::TheInnerLight
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::AnyOf(&[Filter::Colors(Colors::GREEN), Filter::Colors(Colors::WHITE)]),
                ]),
            ))
            .effect(&return_to_battlefield(target())),
        Ability::chapter(2)
            .target(&TargetSpec::creature())
            .effect(&delay_with(3, target())),
        Ability::chapter(3).effect(&sequence(&[
            Effect::GainLife {
                player: you(),
                amount: Amount::Greatest(Stat::Power, &permanents(creature_you_control())),
            },
            create_tokens(you(), &TREASURE, 1),
        ])),
        Ability::triggered(
            &const {
                Trigger::deals_damage(
                    Subject::Carried(Filter::Any),
                    Dealing::Combat,
                    DealtTo::Player,
                )
                .until(Duration::EndOfTurn)
            },
        )
        .effect(&Effect::Draw {
            player: you(),
            count: Amount::Carried,
        }),
    ])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SAGA: &str = Card::TheInnerLight;
    const BEAR: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The chosen creature's combat damage draws that many cards")
                .permanents(P0, &[Permanent::new(SAGA).counters(CounterKind::Lore, 1)])
                .battlefield(P0, &[BEAR])
                .library(P0, &[Card::Plains; 6])
                .library(P1, &[Card::Plains; 6])
                .actions(&[
                    ME.done_attacking(),
                    advance_to(3, TurnStep::PrecombatMain),
                    Resolve,
                    ME.passes(),
                    ME.attacks_with(BEAR),
                    advance_to(3, TurnStep::PostcombatMain),
                    THEM.life(18),
                    ME.has_cards(Zone::Hand, 3),
                ]),
        ];
}
