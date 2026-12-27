//! Permanents that one effect puts onto the battlefield under several players' control.

use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{Player, Resolve, advance_to, stack};

use super::{ADELINE, POD, REKI, URZA};
use crate::names;

const KAMBAL: &str = names::KAMBAL_PROFITEERING_MAYOR;
const MANDRILL: &str = names::ELEPHANT_MANDRILL;
const FOOD: &str = "Food Token";

/// "Each player creates a Food token" is one event for all three players, so Kambal's ability,
/// which triggers only once each turn, copies the Food of both opponents.
pub const FOOD_FOR_EACH_PLAYER: &[Scenario] = &[POD
    .titled("Kambal copies the tokens that two opponents created together")
    .interaction(&[ADELINE, URZA, REKI, MANDRILL])
    .at(2, P1, TurnStep::PrecombatMain)
    .battlefield(P0, &[KAMBAL])
    .battlefield(P1, &[names::FOREST; 3])
    .hand(P1, &[MANDRILL])
    .actions(&[
        Player(P1).casts(MANDRILL),
        Resolve,
        Resolve,
        Player(P1).controls(FOOD, 1),
        Player(P0).controls(FOOD, 1),
        Player(P0).chooses(DecisionKind::TriggerOrder, KAMBAL),
        stack(2),
        Resolve,
        Resolve,
        stack(1),
        Resolve,
        Player(P0).controls(FOOD, 3),
        Player(P0).tapped(FOOD, 2),
        Player(P0).life(42),
        Player(P1).life(38),
    ])];

const AUDIENCE: &str = names::CAPTIVE_AUDIENCE;

/// "This enchantment enters under the control of an opponent of your choice." Its new controller's
/// upkeep makes its ability trigger, and "each opponent" is every other player.
pub const AUDIENCE_OPPONENT: &[Scenario] = &[POD
    .titled("Captive Audience enters under the control of the opponent its caster chooses")
    .interaction(&[ADELINE, URZA, REKI])
    .battlefield(
        P0,
        &[
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::MOUNTAIN,
            names::MOUNTAIN,
            names::MOUNTAIN,
        ],
    )
    .hand(P0, &[AUDIENCE])
    .actions(&[
        Player(P0).casts(AUDIENCE),
        Resolve,
        Player(P0).chooses_player(Player(P2)),
        Player(P0).controls(AUDIENCE, 0),
        Player(P1).controls(AUDIENCE, 0),
        Player(P2).controls(AUDIENCE, 1),
    ])];

const ARBITER: &str = names::ALHAMMARRET_HIGH_ARBITER;
const BOLT: &str = names::LIGHTNING_BOLT;
const BEARS: &str = names::GRIZZLY_BEARS;
const SHOCK: &str = names::SHOCK;

/// "Each opponent reveals their hand. You choose the name of a nonland card revealed this way."
/// One card is picked among both hands, and neither opponent can cast a spell with its name.
pub const ONE_NAME_FROM_TWO_HANDS: &[Scenario] = &[POD
    .titled("Alhammarret names one card of two opponents' hands, and stops both of them")
    .interaction(&[ADELINE, URZA, REKI, BOLT, SHOCK])
    .battlefield(P0, &[names::ISLAND; 7])
    .hand(P0, &[ARBITER])
    .battlefield(P1, &[names::MOUNTAIN])
    .hand(P1, &[BEARS, names::FOREST])
    .battlefield(P2, &[names::MOUNTAIN])
    .hand(P2, &[BOLT, SHOCK])
    .library(P1, &[BOLT])
    .library(P2, &[names::ISLAND])
    .actions(&[
        Player(P0).casts(ARBITER),
        Resolve,
        // The Bears of one hand, and the Bolt and Shock of the other.
        Player(P0).deciding(DecisionKind::ChooseObject, 3),
        Player(P0).picks(BOLT),
        Player(P0).controls(ARBITER, 1),
        // P1 draws a Bolt, and may only pass or play the Forest.
        advance_to(2, TurnStep::PrecombatMain),
        Player(P1).deciding(DecisionKind::Priority, 2),
        Player(P1).passes(),
        // P2 may pass, play the Island drawn or cast Shock, and not Bolt.
        advance_to(3, TurnStep::PrecombatMain),
        Player(P2).deciding(DecisionKind::Priority, 3),
    ])];
