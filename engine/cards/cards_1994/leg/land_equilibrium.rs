// Generated from the card store by `just card header`: notes go below the end marker.
//! Land Equilibrium {2}{U}{U}
//! Enchantment
//!
//! If an opponent who controls at least as many lands as you do would put a land onto the
//! battlefield, that player instead puts that land onto the battlefield then sacrifices a land of
//! their choice.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LAND: Filter = Filter::Types(Types::LAND);

/// The lands that the player being asked about controls.
const THEIR_LANDS: Objects = Objects::InZoneOf {
    zone: Zone::Battlefield,
    players: &Players::You,
    filter: LAND,
};

/// The lands that this enchantment's controller controls.
const LANDS_OF_CONTROLLER: Objects = Objects::InZoneOf {
    zone: Zone::Battlefield,
    players: &Players::ControllerOf(Objects::This),
    filter: LAND,
};

pub static CARD: CardDef = Printed::LandEquilibrium
    .abilities(&[Ability::replacing(&Replacement::entering_costs_sacrifice(
        Players::Who(
            &Players::EachOpponent,
            &Condition::Compare(
                Amount::Count(&THEIR_LANDS),
                Comparison::AtLeast,
                Amount::Count(&LANDS_OF_CONTROLLER),
            ),
        ),
        &LAND,
        &LAND,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EQUILIBRIUM: &str = Card::LandEquilibrium;
    const ISLAND: &str = Card::Island;
    const FOREST: &str = Card::Forest;
    const MOUNTAIN: &str = Card::Mountain;

    const THEIR_TURN: Scenario = Scenario::new("their turn")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[EQUILIBRIUM, ISLAND, ISLAND]);

    pub const SCENARIOS: &[Scenario] = &[
        THEIR_TURN
            .titled("an opponent with as many lands sacrifices one for the land they play")
            .battlefield(P1, &[FOREST, FOREST])
            .hand(P1, &[MOUNTAIN])
            .actions(&[
                THEM.plays(MOUNTAIN),
                THEM.picks(FOREST),
                THEM.controls(FOREST, 1),
                THEM.controls(MOUNTAIN, 1),
            ]),
        THEIR_TURN
            .titled("the land that entered may be the one sacrificed")
            .battlefield(P1, &[FOREST, FOREST])
            .hand(P1, &[MOUNTAIN])
            .actions(&[
                THEM.plays(MOUNTAIN),
                THEM.picks(MOUNTAIN),
                THEM.controls(FOREST, 2),
                THEM.has(Zone::Graveyard, MOUNTAIN, 1),
            ]),
        THEIR_TURN
            .titled("an opponent with fewer lands sacrifices none")
            .battlefield(P1, &[FOREST])
            .hand(P1, &[MOUNTAIN])
            .actions(&[
                THEM.plays(MOUNTAIN),
                THEM.controls(FOREST, 1),
                THEM.controls(MOUNTAIN, 1),
            ]),
        THEIR_TURN
            .titled("a land that a spell puts onto the battlefield costs one too")
            .interaction(&[Card::RampantGrowth])
            .battlefield(P1, &[FOREST, FOREST])
            .hand(P1, &[Card::RampantGrowth])
            .library(P1, &[MOUNTAIN; 3])
            .actions(&[
                THEM.casts(Card::RampantGrowth),
                Resolve,
                THEM.picks_up_to(MOUNTAIN),
                THEM.picks(FOREST),
                THEM.controls(FOREST, 1),
                THEM.controls(MOUNTAIN, 1),
                THEM.has(Zone::Graveyard, FOREST, 1),
            ]),
        THEIR_TURN
            .titled("a player whom opponents can't cause to sacrifice keeps every land")
            .interaction(&[Card::SigardaHostOfHerons])
            .battlefield(P1, &[FOREST, FOREST, Card::SigardaHostOfHerons])
            .hand(P1, &[MOUNTAIN])
            .actions(&[
                THEM.plays(MOUNTAIN),
                THEM.controls(FOREST, 2),
                THEM.controls(MOUNTAIN, 1),
            ]),
        Scenario::new("its controller's own land costs nothing")
            .battlefield(P0, &[EQUILIBRIUM, ISLAND, ISLAND])
            .hand(P0, &[FOREST])
            .actions(&[
                ME.plays(FOREST),
                ME.controls(ISLAND, 2),
                ME.controls(FOREST, 1),
            ]),
        Scenario::new("each of two asks the opponent for a sacrifice")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[EQUILIBRIUM, EQUILIBRIUM, ISLAND, ISLAND])
            .battlefield(P1, &[FOREST, FOREST])
            .hand(P1, &[MOUNTAIN])
            .actions(&[
                THEM.plays(MOUNTAIN),
                THEM.picks(FOREST),
                THEM.picks(FOREST),
                THEM.controls(FOREST, 0),
                THEM.controls(MOUNTAIN, 1),
            ]),
        Scenario::new("of three players the one with as many lands as its controller is asked")
            .seats(3)
            .at(3, P2, TurnStep::PrecombatMain)
            .battlefield(P0, &[EQUILIBRIUM, ISLAND, ISLAND])
            .battlefield(P1, &[FOREST])
            .battlefield(P2, &[FOREST, FOREST])
            .hand(P2, &[MOUNTAIN])
            .actions(&[
                Player(P2).plays(MOUNTAIN),
                Player(P2).picks(FOREST),
                Player(P2).controls(FOREST, 1),
                THEM.controls(FOREST, 1),
                ME.controls(ISLAND, 2),
            ]),
    ];
}
