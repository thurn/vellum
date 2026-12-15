// Generated from the card store by `just card header`: notes go below the end marker.
//! Chemister's Insight {3}{U}
//! Instant
//!
//! Draw two cards.
//! Jump-start (You may cast this card from your graveyard by discarding a card in addition to
//! paying its other costs. Then exile this card.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChemistersInsight
    .abilities(&[Ability::spell().effect(&draw(you(), 2))])
    .casting(&[CastingOption::keyed(CostKeyword::JumpStart, ManaCost::NONE)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const INSIGHT: &str = Card::ChemistersInsight;
    const JUMP_START: Action = Action::Cast {
        player: P0,
        card: INSIGHT,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };
    const ISLANDS: [&str; 4] = [Card::Island, Card::Island, Card::Island, Card::Island];

    pub const SCENARIOS: &[Scenario] = &[
        // Jump-start from the graveyard pays {3}{U} and discards a card, draws two, then exiles.
        Scenario::new("cast from the graveyard with jump-start, draws two, then exiled")
            .battlefield(P0, &ISLANDS)
            .graveyard(P0, &[INSIGHT])
            .hand(P0, &[Card::Swamp])
            .library(P0, &[Card::Island, Card::Mountain, Card::Forest])
            .actions(&[
                JUMP_START,
                Resolve,
                ME.has(Zone::Hand, Card::Swamp, 0),
                ME.has(Zone::Graveyard, Card::Swamp, 1),
                ME.has_cards(Zone::Hand, 2),
                ME.has(Zone::Exile, INSIGHT, 1),
                ME.has(Zone::Graveyard, INSIGHT, 0),
            ]),
        // A spell cast using jump-start is exiled even when countered.
        Scenario::new("countered while jump-started, it is exiled")
            .battlefield(P0, &ISLANDS)
            .graveyard(P0, &[INSIGHT])
            .hand(P0, &[Card::Swamp])
            .battlefield(P1, &[Card::Island, Card::Island])
            .hand(P1, &[Card::Counterspell])
            .actions(&[
                JUMP_START,
                THEM.casts(Card::Counterspell),
                ME.has_cards(Zone::Hand, 0),
                ME.has(Zone::Exile, INSIGHT, 1),
                ME.has(Zone::Graveyard, INSIGHT, 0),
            ]),
        // Jump-start keeps the instant's timing permission, so it can be cast on the opponent's turn.
        Scenario::new("in the graveyard on the opponent's turn, cast at instant speed")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &ISLANDS)
            .graveyard(P0, &[INSIGHT])
            .hand(P0, &[Card::Swamp])
            .library(P0, &[Card::Island, Card::Mountain, Card::Forest])
            .battlefield(P1, &[Card::Island, Card::Island])
            .hand(P1, &[Prop::Vanilla])
            .actions(&[
                THEM.casts(Prop::Vanilla),
                ME.deciding(DecisionKind::Priority, 2),
                JUMP_START,
                Resolve,
                ME.has(Zone::Graveyard, Card::Swamp, 1),
                ME.has(Zone::Exile, INSIGHT, 1),
                ME.has(Zone::Graveyard, INSIGHT, 0),
            ]),
        // With an empty hand, jump-start's discard cost cannot be paid, so it is not offered.
        Scenario::new("with an empty hand, jump-start is not offered")
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Prop::Vanilla,
                ],
            )
            .graveyard(P0, &[INSIGHT])
            .actions(&[
                ME.deciding(DecisionKind::Attacker, 2),
                ME.has(Zone::Graveyard, INSIGHT, 1),
            ]),
    ];
}
