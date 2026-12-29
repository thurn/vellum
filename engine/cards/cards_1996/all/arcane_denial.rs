// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcane Denial {1}{U}
//! Instant
//!
//! Counter target spell. Its controller may draw up to two cards at the beginning of the next
//! turn's upkeep.
//! You draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcaneDenial
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&sequence(&[
                counter(target()),
                delay_for_player(1, Players::ControllerOf(target())),
                delay(2),
            ])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep))
            .effect(&draw_up_to(Players::ThatPlayer, 2)),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(0)
        .refers(&[(0, Reference::It)])
        .joined(&[Join::Stop, Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Arcane Denial counters a spell and both players draw next upkeep")
                .at(2, P1, TurnStep::PrecombatMain)
                .hand(P0, &[Card::ArcaneDenial])
                .hand(P1, &[Card::GrizzlyBears])
                .battlefield(P0, &[Card::Island, Card::Island])
                .battlefield(P1, &[Card::Forest, Card::Forest])
                .library(P0, &[Card::Island, Card::Island])
                .library(P1, &[Card::Forest, Card::Forest, Card::Forest])
                .actions(&[
                    THEM.casts(Card::GrizzlyBears),
                    ME.casts(Card::ArcaneDenial),
                    ME.has(Zone::Hand, Card::Island, 0),
                    THEM.has(Zone::Hand, Card::Forest, 0),
                    Action::order_trigger(P0, Card::ArcaneDenial, 1),
                    THEM.chooses_number(2),
                    THEM.has(Zone::Hand, Card::Forest, 2),
                    ME.has(Zone::Hand, Card::Island, 2),
                ]),
        ];
}
