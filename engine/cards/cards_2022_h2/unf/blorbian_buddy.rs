// Generated from the card store by `just card header`: notes go below the end marker.
//! Blorbian Buddy {G}
//! Creature — Alien Guest, 1/1
//!
//! Trample
//! {G}, {T}: You get {TK} (a ticket counter).
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlorbianBuddy
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP])).effect(&add_player_counters(
            you(),
            CounterKind::Ticket,
            1,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// "Eldrazi Guacamole Tightrope", whose first power and toughness is 1/4 for two tickets.
    const SHEETS: &[vellum_card::SheetId] = &[vellum_card::SheetId::new(1)];
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("ticket counters accumulate with no sticker sheets")
            .battlefield(
                P0,
                &[
                    Card::BlorbianBuddy,
                    Card::BlorbianBuddy,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .actions(&[
                ME.activates(Card::BlorbianBuddy, 0),
                Resolve,
                ME.player_counters(CounterKind::Ticket, 1),
                ME.activates(Card::BlorbianBuddy, 0),
                Resolve,
                ME.player_counters(CounterKind::Ticket, 2),
            ]),
        Scenario::new("the ability can't be activated without green mana")
            .hand(P0, &[Card::Forest])
            .battlefield(P0, &[Card::BlorbianBuddy, Card::Swamp])
            .actions(&[ME.can_activate(Card::BlorbianBuddy, false)]),
        Scenario::new("a tapped Blorbian Buddy can't activate again")
            .battlefield(P0, &[Card::BlorbianBuddy, Card::Forest, Card::Forest])
            .actions(&[
                ME.activates(Card::BlorbianBuddy, 0),
                Resolve,
                ME.player_counters(CounterKind::Ticket, 1),
                ME.can_activate(Card::BlorbianBuddy, false),
            ]),
        Scenario::new("a ticket is spent when a later effect places a sticker")
            .hand(P0, &[Card::Scampire])
            .graveyard(P0, &[BEARS])
            .battlefield(
                P0,
                &[
                    Card::BlorbianBuddy,
                    Card::Forest,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .sticker_sheets(P0, SHEETS)
            .interaction(&[Card::Scampire])
            .actions(&[
                ME.activates(Card::BlorbianBuddy, 0),
                Resolve,
                ME.casts(Card::Scampire),
                Resolve,
                Resolve,
                ME.puts_sticker(0, 8),
                ME.pt_in(Zone::Graveyard, BEARS, 1, 4),
                ME.player_counters(CounterKind::Ticket, 0),
            ]),
    ];
}
