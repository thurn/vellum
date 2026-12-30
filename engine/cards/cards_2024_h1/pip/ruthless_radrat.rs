// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruthless Radrat {1}{B}{B}
//! Creature — Rat Mutant, 2/2
//!
//! Squad—Exile four cards from your graveyard. (As an additional cost to cast this spell, you may
//! pay its squad cost any number of times. When this creature enters, create that many tokens that
//! are copies of it.)
//! Menace (This creature can't be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SQUAD_COST: Cost = Cost::of_parts(&[CostPart::exile(4, Zone::Graveyard, Filter::Any)]);

pub static CARD: CardDef = Printed::RuthlessRadrat
    .keywords(Keywords::MENACE)
    .casting(&[CastingOption::squad_cost(&SQUAD_COST)])
    .abilities(&[Ability::SQUAD])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RADRAT: &str = Card::RuthlessRadrat;

    pub const SCENARIOS: &[Scenario] = &[
        // Fewer than four graveyard cards: forced zero is skipped and no squad prompt appears.
        Scenario::new("Ruthless Radrat with three graveyard cards skips squad")
            .battlefield(P0, &[Card::Swamp; 3])
            .graveyard(P0, &[Card::Swamp; 3])
            .hand(P0, &[RADRAT])
            .actions(&[
                ME.casts(RADRAT),
                Resolve,
                ME.controls(RADRAT, 1),
                ME.has(Zone::Graveyard, Card::Swamp, 3),
                ME.has(Zone::Exile, Card::Swamp, 0),
            ]),
        // Exactly four graveyard cards: paying squad once exiles all four and makes one copy.
        Scenario::new("Ruthless Radrat with four graveyard cards makes one token copy")
            .battlefield(P0, &[Card::Swamp; 3])
            .graveyard(P0, &[Card::Swamp; 4])
            .hand(P0, &[RADRAT])
            .actions(&[
                ME.casts(RADRAT),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                Resolve,
                Resolve,
                ME.controls(RADRAT, 2),
                ME.has(Zone::Graveyard, Card::Swamp, 0),
                ME.has(Zone::Exile, Card::Swamp, 4),
            ]),
        // Eight graveyard cards: paying squad twice exiles all eight and creates two copies
        // simultaneously, with no recursive squad trigger from the tokens.
        Scenario::new("Ruthless Radrat with eight graveyard cards makes two token copies")
            .battlefield(P0, &[Card::Swamp; 3])
            .graveyard(P0, &[Card::Swamp; 8])
            .hand(P0, &[RADRAT])
            .actions(&[
                ME.casts(RADRAT),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                Resolve,
                Resolve,
                ME.controls(RADRAT, 3),
                ME.has(Zone::Graveyard, Card::Swamp, 0),
                ME.has(Zone::Exile, Card::Swamp, 8),
            ]),
        // The bottom card can be left behind, so the player has a real exile choice.
        Scenario::new("Ruthless Radrat chooses eight of nine cards for squad")
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, Prop::Vanilla])
            .battlefield(P1, &[Card::Island, Prop::Flier])
            .graveyard(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Mountain,
                ],
            )
            .graveyard(P1, &[Card::Island])
            .hand(P0, &[RADRAT])
            .actions(&[
                ME.casts(RADRAT),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                ME.picks(Card::Swamp),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, Card::Mountain, 1),
                ME.has(Zone::Exile, Card::Swamp, 8),
                THEM.has(Zone::Graveyard, Card::Island, 1),
                ME.controls(RADRAT, 3),
            ]),
        // Countered after paying squad: the four graveyard cards remain exiled and no tokens enter.
        Scenario::new("Countered Ruthless Radrat keeps exiled cards and makes no tokens")
            .battlefield(P0, &[Card::Swamp; 3])
            .graveyard(P0, &[Card::Swamp; 4])
            .battlefield(P1, &[Card::Island; 2])
            .hand(P0, &[RADRAT])
            .hand(P1, &[Card::Counterspell])
            .actions(&[
                ME.casts(RADRAT),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                THEM.casts(Card::Counterspell),
                ME.controls(RADRAT, 0),
                ME.has(Zone::Graveyard, RADRAT, 1),
                ME.has(Zone::Exile, Card::Swamp, 4),
            ]),
        // Bolted before its squad trigger resolves: the token copy is still created.
        Scenario::new("Ruthless Radrat killed before squad resolves still makes its token")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[Card::Swamp; 3])
            .graveyard(P0, &[Card::Swamp; 4])
            .battlefield(P1, &[Card::Mountain])
            .hand(P0, &[RADRAT])
            .hand(P1, &[Card::LightningBolt])
            .actions(&[
                ME.casts(RADRAT),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                Resolve,
                ME.passes(),
                THEM.casts(Card::LightningBolt),
                THEM.targets(RADRAT),
                Resolve,
                ME.has(Zone::Graveyard, RADRAT, 1),
                ME.controls(RADRAT, 1),
                ME.has(Zone::Exile, Card::Swamp, 4),
            ]),
    ];
}
