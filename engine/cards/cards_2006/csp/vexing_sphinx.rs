// Generated from the card store by `just card header`: notes go below the end marker.
//! Vexing Sphinx {1}{U}{U}
//! Creature — Sphinx, 4/4
//!
//! Flying
//! Cumulative upkeep—Discard a card. (At the beginning of your upkeep, put an age counter on this
//! permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! When this creature dies, draw a card for each age counter on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VexingSphinx
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::cumulative_upkeep(Cost::of_parts(&[CostPart::discard(Filter::Any)])),
        Ability::triggered(&Trigger::DIES).effect(&Effect::Draw {
            player: you(),
            count: Amount::Counters(Objects::This, CounterKind::Age),
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPHINX: &str = Card::VexingSphinx;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("a card is discarded for it, and it dies for a card when none is")
                .at(2, P1, TurnStep::End)
                .battlefield(P0, &[SPHINX])
                .hand(P0, &[Card::Swamp])
                .library(P0, &[Card::Island; 6])
                .library(P1, &[Card::Island; 6])
                .actions(&[
                    advance_to(3, TurnStep::Upkeep),
                    Resolve,
                    ME.yes(),
                    ME.controls(SPHINX, 1),
                    ME.has(Zone::Graveyard, Card::Swamp, 1),
                    advance_to(3, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(5, TurnStep::Upkeep),
                    Resolve,
                    ME.has(Zone::Graveyard, SPHINX, 1),
                    Resolve,
                    ME.has_cards(Zone::Hand, 3),
                ]),
        ];
}
