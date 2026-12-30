// Generated from the card store by `just card header`: notes go below the end marker.
//! Infernal Darkness {2}{B}{B}
//! Enchantment
//!
//! Cumulative upkeep—Pay {B} and 1 life. (At the beginning of your upkeep, put an age counter on
//! this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! If a land is tapped for mana, it produces {B} instead of any other type.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfernalDarkness
    .abilities(&[
        Ability::cumulative_upkeep(Cost::of(mana("{B}"), &[CostPart::Life(1)])),
        Ability::mana_change(&ManaChange::ReplaceType {
            tapped: Filter::Types(Types::LAND),
            to: ManaColor::Black,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DARKNESS: &str = Card::InfernalDarkness;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The upkeep takes {B} and 1 life for each counter, both together")
            .at(2, P1, TurnStep::End)
            .battlefield(P0, &[DARKNESS, Card::Island, Card::Plains])
            .library(P0, &[Card::Swamp; 8])
            .library(P1, &[Card::Swamp; 8])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                ME.life(19),
                ME.controls(DARKNESS, 1),
                advance_to(5, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                ME.life(17),
                ME.tapped(Card::Island, 1),
                ME.tapped(Card::Plains, 1),
                ME.controls(DARKNESS, 1),
            ]),
        Scenario::new("A player with the mana and too little life can't pay")
            .at(2, P1, TurnStep::End)
            .life(P0, 1)
            .permanents(
                P0,
                &[
                    Permanent::new(DARKNESS).counters(CounterKind::Age, 1),
                    Permanent::new(Card::Swamp),
                    Permanent::new(Card::Swamp),
                ],
            )
            .library(P0, &[Card::Swamp; 8])
            .library(P1, &[Card::Swamp; 8])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.has(Zone::Graveyard, DARKNESS, 1),
                ME.life(1),
            ]),
        Scenario::new("Any player's land makes as much black mana as it would have made")
            .interaction(&[Card::AncientTomb, Card::NightsWhisper])
            .battlefield(P0, &[DARKNESS])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P1, &[Card::AncientTomb])
            .hand(P1, &[Card::NightsWhisper])
            .library(P0, &[Card::Swamp; 8])
            .library(P1, &[Card::Swamp; 8])
            .actions(&[
                THEM.casts(Card::NightsWhisper),
                Resolve,
                THEM.tapped(Card::AncientTomb, 1),
                THEM.life(16),
            ]),
    ];
}
