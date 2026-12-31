// Generated from the card store by `just card header`: notes go below the end marker.
//! Command Performance {1}{U}
//! Sorcery
//!
//! Choose two —
//! • Open an Attraction. (Put the top card of your Attraction deck onto the battlefield.)
//! • Roll to visit your Attractions.
//! • You get {TK}{TK}.
//! • You may put a sticker on a nonland permanent you own.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CommandPerformance
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::exactly(2),
        &[
            Mode::new(&open_attractions(you(), 1), &[]),
            Mode::new(&Effect::roll_to_visit(you()), &[]),
            Mode::new(&add_player_counters(you(), CounterKind::Ticket, 2), &[]),
            Mode::new(&may_put_sticker(nonland_permanent_you_own()), &[]),
        ],
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    use vellum_card::AttractionPrint;

    const COMMAND: &str = Card::CommandPerformance;
    const BOOTH: &str = Card::InformationBooth;
    /// A printing of Information Booth.
    const PRINT: &[AttractionPrint] = &[AttractionPrint(49)];
    const ISLANDS: &[&str] = &[Card::Island, Card::Island];
    /// "Eldrazi Guacamole Tightrope": its first picture is in place 3 and its 1/4, for two tickets, in place 8.
    const SHEET: &[SheetId] = &[SheetId::new(1)];

    pub const SCENARIOS: &[Scenario] = &[
        // The roll is chosen first, and the Attraction is still opened before it.
        Scenario::new("Command Performance opens an Attraction before it rolls to visit it")
            .interaction(&[BOOTH])
            .attractions(P0, PRINT)
            .battlefield(P0, ISLANDS)
            .hand(P0, &[COMMAND])
            .library(P0, &[Card::Forest, Card::Plains])
            .rolls(&[6])
            .actions(&[
                ME.casts(COMMAND),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                Resolve,
                ME.controls(BOOTH, 1),
                Resolve,
                ME.has(Zone::Hand, Card::Forest, 1),
            ]),
        // The sticker is chosen first, and the two tickets still arrive before it is paid for.
        Scenario::new("Command Performance gets its tickets before it places a sticker")
            .battlefield(P0, &[Card::Island, Card::Island, Card::GrizzlyBears])
            .hand(P0, &[COMMAND])
            .sticker_sheets(P0, SHEET)
            .actions(&[
                ME.casts(COMMAND),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 3 }),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                Resolve,
                ME.puts_sticker(0, 8),
                ME.pt(Card::GrizzlyBears, 1, 4),
                ME.player_counters(CounterKind::Ticket, 0),
            ]),
        Scenario::new("Command Performance opens an Attraction and gets two tickets")
            .interaction(&[BOOTH])
            .attractions(P0, PRINT)
            .battlefield(P0, ISLANDS)
            .hand(P0, &[COMMAND])
            .actions(&[
                ME.casts(COMMAND),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                Resolve,
                ME.controls(BOOTH, 1),
                ME.player_counters(CounterKind::Ticket, 2),
            ]),
        Scenario::new("Command Performance puts a sticker on the Attraction it just opened")
            .interaction(&[BOOTH])
            .attractions(P0, PRINT)
            .battlefield(P0, ISLANDS)
            .hand(P0, &[COMMAND])
            .sticker_sheets(P0, SHEET)
            .actions(&[
                ME.casts(COMMAND),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 3 }),
                Resolve,
                ME.puts_sticker(0, 3),
                ME.controls(BOOTH, 1),
            ]),
        Scenario::new("Command Performance rolls to visit and gets two tickets")
            .interaction(&[BOOTH])
            .battlefield(P0, &[Card::Island, Card::Island, BOOTH])
            .hand(P0, &[COMMAND])
            .library(P0, &[Card::Forest, Card::Plains])
            .rolls(&[6])
            .actions(&[
                ME.casts(COMMAND),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                Resolve,
                ME.player_counters(CounterKind::Ticket, 2),
                Resolve,
                ME.has(Zone::Hand, Card::Forest, 1),
            ]),
        // The visit's ability waits until the spell has finished.
        Scenario::new("Command Performance rolls to visit and places a sticker")
            .interaction(&[BOOTH])
            .battlefield(P0, &[Card::Island, Card::Island, BOOTH])
            .hand(P0, &[COMMAND])
            .library(P0, &[Card::Forest, Card::Plains])
            .sticker_sheets(P0, SHEET)
            .rolls(&[6])
            .actions(&[
                ME.casts(COMMAND),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 3 }),
                Resolve,
                ME.puts_sticker(0, 3),
                ME.has_cards(Zone::Hand, 0),
                Resolve,
                ME.has(Zone::Hand, Card::Forest, 1),
            ]),
        Scenario::new("Command Performance asks nothing with only lands to put a sticker on")
            .battlefield(P0, ISLANDS)
            .hand(P0, &[COMMAND])
            .sticker_sheets(P0, SHEET)
            .actions(&[
                ME.casts(COMMAND),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 3 }),
                Resolve,
                ME.player_counters(CounterKind::Ticket, 2),
                ME.has(Zone::Graveyard, COMMAND, 1),
            ]),
    ];
}
