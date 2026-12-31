// Generated from the card store by `just card header`: notes go below the end marker.
//! Ticket Turbotubes {3}
//! Artifact
//!
//! {T}: Add one mana of any color.
//! {3}, {T}: You get {TK} (a ticket counter).
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::TicketTurbotubes
        .abilities(&[
            Ability::tap_for_mana(ManaSet::any_color(1)),
            Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
                .effect(&add_player_counters(you(), CounterKind::Ticket, 1)),
        ])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TUBES: &str = Card::TicketTurbotubes;
    const LAND: &str = Card::Mountain;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Ticket Turbotubes pays for a green spell with its mana ability")
            .interaction(&[Card::LlanowarElves])
            .battlefield(P0, &[TUBES])
            .hand(P0, &[Card::LlanowarElves])
            .actions(&[
                ME.casts(Card::LlanowarElves),
                ME.controls(Card::LlanowarElves, 1),
                ME.tapped(TUBES, 1),
            ]),
        Scenario::new("Ticket Turbotubes collects tickets through the stack with no sheets")
            .battlefield(P0, &[TUBES, LAND, LAND, LAND])
            .actions(&[
                ME.activates(TUBES, 1),
                stack(1),
                ME.player_counters(CounterKind::Ticket, 0),
                Resolve,
                ME.player_counters(CounterKind::Ticket, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.activates(TUBES, 1),
                Resolve,
                ME.player_counters(CounterKind::Ticket, 2),
            ]),
        Scenario::new("Ticket Turbotubes can't get a ticket with only two other mana")
            .battlefield(P0, &[TUBES, LAND, LAND])
            .hand(P0, &[LAND])
            .actions(&[ME.can_activate(TUBES, false)]),
        Scenario::new("a tapped Ticket Turbotubes can't get a ticket")
            .permanents(P0, &[Permanent::new(TUBES).tapped()])
            .battlefield(P0, &[LAND, LAND, LAND])
            .hand(P0, &[LAND])
            .actions(&[ME.can_activate(TUBES, false), ME.tapped(TUBES, 1)]),
    ];
}
