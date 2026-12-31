//! Boards with Attraction decks and junkyards ([CR 718](https://yawgatog.com/resources/magic-rules/#R718)).

use vellum_card_names::names::{
    DEADBEAT_ATTENDANT, DEADLY_DISPUTE, FLICKER, GRIZZLY_BEARS, INFORMATION_BOOTH, ISLAND,
    MOUNTAIN, MURDER, PICK_A_BEEBLE, PLAINS, SHATTER, SOL_RING, STEAL_ARTIFACT, STEP_RIGHT_UP,
    SWAMP,
};
use vellum_engine::card::AttractionPrint;
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, GameFormat, P0, P1, P2, P3, P4, P5, Scenario};

use super::shorthand::{LANDS, choose};

/// Three printings of Information Booth in `data/supplements.json`, 218a to 218c, by the number lit
/// up beside 6. The table piles none of them with another.
const BOOTH_TWO: AttractionPrint = AttractionPrint(49);
const BOOTH_THREE: AttractionPrint = AttractionPrint(50);
const BOOTH_FOUR: AttractionPrint = AttractionPrint(51);

/// Six players play for ante, and the opponent the phone pager shows first has an Attraction
/// deck, so their piles reach as far along their strip as any can.
const ANTE_SIX: Scenario = Scenario::new("ante-six-players")
    .seats(6)
    .format(GameFormat::Commander)
    .at(7, P0, TurnStep::PrecombatMain)
    .attractions(P1, &[BOOTH_TWO, BOOTH_THREE])
    .ante(P0, &[MOUNTAIN])
    .ante(P1, &[GRIZZLY_BEARS])
    .ante(P2, &[PLAINS])
    .ante(P3, &[ISLAND])
    .ante(P4, &[SWAMP])
    .ante(P5, &[SOL_RING])
    .hand(P0, &[MOUNTAIN, SHATTER])
    .battlefield(P0, &[MOUNTAIN])
    .battlefield(P1, &[GRIZZLY_BEARS, ISLAND])
    .library(P0, LANDS)
    .library(P1, LANDS)
    .library(P2, LANDS)
    .library(P3, LANDS)
    .library(P4, LANDS)
    .library(P5, LANDS);

/// Step Right Up opens two Attractions in the deck's order and Deadbeat Attendant opens a third,
/// which leaves one card in the deck. The opponent's deck keeps its two.
const OPENS: Scenario = Scenario::new("attraction-opens")
    .at(5, P0, TurnStep::PrecombatMain)
    .attractions(P0, &[BOOTH_TWO, BOOTH_THREE, BOOTH_FOUR, BOOTH_TWO])
    .attractions(P1, &[BOOTH_THREE, BOOTH_FOUR])
    // Murder stays castable, so the recording ends in this main phase.
    .battlefield(P0, &[SWAMP; 9])
    .hand(P0, &[STEP_RIGHT_UP, DEADBEAT_ATTENDANT, MURDER])
    .library(P0, LANDS)
    .battlefield(P1, &[GRIZZLY_BEARS, ISLAND, ISLAND])
    .library(P1, LANDS)
    .actions(&[
        Action::cast(P0, STEP_RIGHT_UP),
        Action::Resolve,
        Action::cast(P0, DEADBEAT_ATTENDANT),
        Action::Resolve,
        Action::Resolve,
    ]);

/// The human exiles their Attraction with Flicker and gets it back, then steals the opponent's
/// Attraction and sacrifices it, so that it goes to the opponent's junkyard, and destroys their
/// ordinary artifact, which goes to the graveyard. Their own Attraction is destroyed last.
const LEAVES: Scenario = Scenario::new("attraction-junkyard")
    .at(7, P0, TurnStep::PrecombatMain)
    .attractions(P0, &[BOOTH_TWO, BOOTH_THREE])
    .attractions(P1, &[BOOTH_FOUR])
    .battlefield(
        P0,
        &[
            INFORMATION_BOOTH,
            PLAINS,
            PLAINS,
            ISLAND,
            ISLAND,
            ISLAND,
            ISLAND,
            SWAMP,
            SWAMP,
            MOUNTAIN,
            MOUNTAIN,
            MOUNTAIN,
            MOUNTAIN,
        ],
    )
    .hand(
        P0,
        &[FLICKER, STEAL_ARTIFACT, DEADLY_DISPUTE, SHATTER, SHATTER],
    )
    .library(P0, LANDS)
    .battlefield(P1, &[PICK_A_BEEBLE, SOL_RING, ISLAND, ISLAND])
    .library(P1, LANDS)
    .actions(&[
        Action::cast(P0, FLICKER),
        choose(P0, DecisionKind::Target, INFORMATION_BOOTH),
        Action::Resolve,
        Action::cast(P0, STEAL_ARTIFACT),
        choose(P0, DecisionKind::Target, PICK_A_BEEBLE),
        Action::Resolve,
        Action::cast(P0, DEADLY_DISPUTE),
        choose(P0, DecisionKind::ChooseObject, PICK_A_BEEBLE),
        Action::Resolve,
        Action::cast(P0, SHATTER),
        choose(P0, DecisionKind::Target, SOL_RING),
        Action::Resolve,
        Action::cast(P0, SHATTER),
        choose(P0, DecisionKind::Target, INFORMATION_BOOTH),
        Action::Resolve,
    ]);

pub(super) const ATTRACTIONS: &[Scenario] = &[ANTE_SIX, OPENS, LEAVES];
