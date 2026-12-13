//! Values a permanent chooses as it enters and the abilities that read them back
//! ([CR 607.2d]): "If an object has an ability printed on it that causes a player to 'choose a
//! [value]' and an ability printed on it that refers to 'the chosen [value],' ... those
//! abilities are linked."
//!
//! [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names;

const DOLL: &str = names::STUFFY_DOLL;
const MOUNTAIN: &str = names::MOUNTAIN;

/// Stuffy Doll chooses the opponent as it enters, and its "{T}: This creature deals 1 damage
/// to itself." makes its trigger deal that 1 damage to the chosen player on its controller's
/// next turn. It is indestructible, so it stays.
pub const CHOSEN_PLAYER: &[Scenario] =
    &[
        Scenario::new("Stuffy Doll chooses the opponent and its tap deals 1 damage to them")
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .hand(P0, &[DOLL])
            .actions(&[
                ME.casts(DOLL),
                Resolve,
                ME.chooses_player(THEM),
                ME.has(Zone::Battlefield, DOLL, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.activates(DOLL, 2),
                Resolve,
                Resolve,
                THEM.life(19),
                ME.life(20),
                ME.has(Zone::Battlefield, DOLL, 1),
            ]),
    ];
