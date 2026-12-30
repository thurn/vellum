// Generated from the card store by `just card header`: notes go below the end marker.
//! Fade Away {2}{U}
//! Sorcery
//!
//! For each creature, its controller sacrifices a permanent of their choice unless they pay {1}.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FadeAway
    .abilities(&[Ability::spell().effect(&Effect::ForEachObject {
        objects: permanents(creature()),
        effect: &unless(
            &sacrifice_chosen(Players::ControllerOf(Objects::Each), Filter::Any, 1),
            Players::ControllerOf(Objects::Each),
            Cost::of(mana("{1}"), &[]),
        ),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FADE: &str = Card::FadeAway;
    const CREATURE: &str = Prop::Vanilla;
    const OTHER: &str = Prop::Flier;
    const ISLAND: &str = Card::Island;
    const FOREST: &str = Card::Forest;
    const P2_PLAYER: Player = Player(P2);

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("each player pays for some creatures and all sacrifices wait for both")
            .at(1, P0, TurnStep::PrecombatMain)
            .hand(P0, &[FADE])
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, CREATURE])
            .battlefield(P1, &[CREATURE, OTHER, FOREST])
            .actions(&[
                ME.casts(FADE),
                Resolve,
                ME.chooses_number(1),
                THEM.chooses_number(1),
                THEM.picks(FOREST),
                ME.controls(CREATURE, 1),
                THEM.has(Zone::Graveyard, FOREST, 1),
                THEM.controls(CREATURE, 1),
                THEM.controls(OTHER, 1),
            ]),
        Scenario::new("paying nothing sacrifices as many permanents as there are creatures")
            .at(1, P0, TurnStep::PrecombatMain)
            .hand(P0, &[FADE])
            .battlefield(P0, &[ISLAND; 3])
            .battlefield(P1, &[CREATURE, OTHER])
            .actions(&[
                ME.casts(FADE),
                Resolve,
                THEM.has(Zone::Graveyard, CREATURE, 1),
                THEM.has(Zone::Graveyard, OTHER, 1),
                ME.controls(ISLAND, 3),
            ]),
        Scenario::new("three players choose in turn order")
            .seats(3)
            .at(1, P0, TurnStep::PrecombatMain)
            .hand(P0, &[FADE])
            .battlefield(P0, &[ISLAND; 3])
            .battlefield(P1, &[CREATURE, FOREST])
            .battlefield(P2, &[OTHER, FOREST])
            .actions(&[
                ME.casts(FADE),
                Resolve,
                THEM.chooses_number(0),
                P2_PLAYER.chooses_number(0),
                THEM.picks(CREATURE),
                P2_PLAYER.picks(FOREST),
                THEM.has(Zone::Graveyard, CREATURE, 1),
                P2_PLAYER.has(Zone::Graveyard, FOREST, 1),
                P2_PLAYER.controls(OTHER, 1),
            ]),
    ];
}
