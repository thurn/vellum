// Generated from the card store by `just card header`: notes go below the end marker.
//! Cast Through Time {4}{U}{U}{U}
//! Enchantment
//!
//! Instant and sorcery spells you control have rebound. (Exile the spell as it resolves if you cast
//! it from your hand. At the beginning of your next upkeep, you may cast that card from exile
//! without paying its mana cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CastThroughTime
    .abilities(&[Ability::rule_change(&RuleChange::spells_have_rebound(
        instant_or_sorcery(),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "A Shock given rebound is cast again from exile and then goes to the graveyard",
        )
        .interaction(&[Card::Shock])
        .hand(P0, &[Card::Shock])
        .battlefield(P0, &[Card::CastThroughTime, Card::Mountain])
        .library(P0, &[Card::Island; 6])
        .library(P1, &[Card::Island; 6])
        .actions(&[
            ME.casts(Card::Shock),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
            ME.has(Zone::Exile, Card::Shock, 1),
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, Card::Shock),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(16),
            ME.has(Zone::Graveyard, Card::Shock, 1),
            ME.has(Zone::Exile, Card::Shock, 0),
        ]),
        Scenario::new("Lightning Bolt gets no rebound once Cast Through Time is destroyed")
            .interaction(&[Card::LightningBolt, Card::Naturalize])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Forest,
                    Card::Forest,
                    Card::CastThroughTime,
                ],
            )
            .hand(P0, &[Card::LightningBolt, Card::Naturalize])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::Naturalize),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::LightningBolt),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 17,
                }),
            ]),
    ];
}
