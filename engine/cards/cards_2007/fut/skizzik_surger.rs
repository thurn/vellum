// Generated from the card store by `just card header`: notes go below the end marker.
//! Skizzik Surger {4}{R}{R}
//! Creature — Elemental, 6/4
//!
//! Haste
//! Echo—Sacrifice two lands. (At the beginning of your upkeep, if this came under your control
//! since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkizzikSurger
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::echo_cost(Cost::of_parts(&[
        CostPart::sacrifice_n(Filter::Types(Types::LAND), 2),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Skizzik Surger: its echo is paid by sacrificing two lands")
                .battlefield(P0, &[Card::Mountain; 7])
                .hand(P0, &[Card::SkizzikSurger])
                .actions(&[
                    ME.casts(Card::SkizzikSurger),
                    Resolve,
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(3, TurnStep::Upkeep),
                    ME.passes(),
                    ME.picks_up_to(Card::Mountain),
                    ME.controls(Card::SkizzikSurger, 1),
                    ME.controls(Card::Mountain, 5),
                    ME.has(Zone::Graveyard, Card::Mountain, 2),
                ]),
        ];
}
