//! Which spell of the turn a spell was ([`vellum_card::Filter::SpellCastOrdinalThisTurn`]) among
//! three players, one of whom leaves the game after casting.

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Scenario};
use vellum_scenario_types::Player;

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::{names, props};

const GUESS: &str = names::SECOND_GUESS;
const FIRST: &str = props::FLASH_CREATURE.card;
const SECOND: &str = props::VANILLA.card;

/// The first spell was cast by a player who has since left, and it was cast all the same.
pub const AFTER_A_CASTER_LEFT: &[Scenario] = &[POD
    .titled("the second spell is still the second after the first's caster leaves the game")
    .interaction(&[ADELINE, URZA, REKI])
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[names::ISLAND; 2])
    .hand(P0, &[SECOND])
    .battlefield(P1, &[names::SWAMP; 3])
    .hand(P1, &[FIRST])
    .battlefield(P2, &[names::ISLAND; 2])
    .hand(P2, &[GUESS])
    .actions(&[
        Player(P0).passes(),
        Player(P1).casts(FIRST),
        Action::Concede { player: P1 },
        Player(P0).casts(SECOND),
        Player(P2).casts(GUESS),
        Player(P0).controls(SECOND, 0),
        Player(P0).has(Zone::Graveyard, SECOND, 1),
    ])];

/// This module's scenarios by the card that has the filter, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(GUESS, AFTER_A_CASTER_LEFT)];
