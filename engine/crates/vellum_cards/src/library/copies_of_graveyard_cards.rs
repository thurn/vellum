//! A permanent that becomes a copy of a card in a graveyard: it takes what is printed on the card
//! ([CR 707.2]) and does not enter the battlefield, so nothing about entering happens.
//!
//! [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072

use vellum_engine::state::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::prelude::DecisionKind;
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const WOODLAND: &str = names::SHIFTING_WOODLAND;
const LOOTER: &str = names::LIKENESS_LOOTER;
const SUPPLIER: &str = names::STITCHERS_SUPPLIER;
const DELVER: &str = names::DELVER_OF_SECRETS;
const CRYPT: &str = names::TORMODS_CRYPT;
const WEIGHT: &str = names::DEAD_WEIGHT;
const BOLT: &str = names::LIGHTNING_BOLT;
const BEARS: &str = props::GREEN_CREATURE.card;
const WALKER: &str = props::PLANESWALKER.card;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;
const FORESTS: &[&str] = &[WOODLAND, FOREST, FOREST, FOREST, FOREST];
/// The place of the ability among the land's: after its replacement and its mana ability.
const BECOME: u8 = 2;

const COPIES: &[Scenario] = &[
    Scenario::new("A land is a copy of a creature card in a graveyard until the turn ends")
        .interaction(&[WEIGHT])
        .battlefield(P0, FORESTS)
        .graveyard(P0, &[BEARS, ISLAND, WEIGHT, WALKER])
        .library(P0, &[ISLAND; 3])
        .actions(&[
            ME.activates(WOODLAND, BECOME),
            ME.targets(BEARS),
            Resolve,
            ME.controls(WOODLAND, 0),
            ME.pt(BEARS, 2, 2),
            ME.has(Zone::Graveyard, BEARS, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
            advance_to(2, TurnStep::Upkeep),
            ME.controls(BEARS, 0),
            ME.controls(WOODLAND, 1),
        ]),
    Scenario::new("A land that becomes a copy of a creature card does not enter")
        .interaction(&[WEIGHT, SUPPLIER])
        .battlefield(P0, FORESTS)
        .graveyard(P0, &[SUPPLIER, ISLAND, WEIGHT, WALKER])
        .library(P0, &[ISLAND; 5])
        .actions(&[
            ME.activates(WOODLAND, BECOME),
            ME.targets(SUPPLIER),
            Resolve,
            ME.controls(SUPPLIER, 1),
            stack(0),
            ME.has_cards(Zone::Graveyard, 4),
        ]),
    Scenario::new("A copy of a double-faced card in a graveyard has its front face")
        .interaction(&[WEIGHT, DELVER])
        .battlefield(P0, FORESTS)
        .graveyard(P0, &[DELVER, ISLAND, WEIGHT, WALKER])
        .actions(&[
            ME.activates(WOODLAND, BECOME),
            ME.targets(DELVER),
            Resolve,
            ME.pt(DELVER, 1, 1),
        ]),
    Scenario::new("A copy keeps the counters that were on the land")
        .interaction(&[WEIGHT])
        .battlefield(P0, &[FOREST; 4])
        .permanents(
            P0,
            &[Permanent::new(WOODLAND).counters(CounterKind::PlusOne, 1)],
        )
        .graveyard(P0, &[BEARS, ISLAND, WEIGHT, WALKER])
        .actions(&[
            ME.activates(WOODLAND, BECOME),
            ME.targets(BEARS),
            Resolve,
            ME.pt(BEARS, 3, 3),
        ]),
    Scenario::new("A copy of a planeswalker card has no loyalty and dies")
        .interaction(&[WEIGHT])
        .battlefield(P0, FORESTS)
        .graveyard(P0, &[BEARS, ISLAND, WEIGHT, WALKER])
        .actions(&[
            ME.activates(WOODLAND, BECOME),
            ME.targets(WALKER),
            Resolve,
            ME.controls(WALKER, 0),
            ME.has(Zone::Graveyard, WOODLAND, 1),
        ]),
    Scenario::new("A copy of an Aura card is attached to nothing and dies")
        .interaction(&[WEIGHT])
        .battlefield(P0, FORESTS)
        .graveyard(P0, &[BEARS, ISLAND, WEIGHT, WALKER])
        .actions(&[
            ME.activates(WOODLAND, BECOME),
            ME.targets(WEIGHT),
            Resolve,
            ME.controls(WEIGHT, 0),
            ME.has(Zone::Graveyard, WOODLAND, 1),
        ]),
    Scenario::new("A target that has left the graveyard leaves the land as it is")
        .interaction(&[WEIGHT, CRYPT])
        .battlefield(P0, &[WOODLAND, FOREST, FOREST, FOREST, FOREST, CRYPT])
        .graveyard(P0, &[BEARS, ISLAND, WEIGHT, WALKER])
        .actions(&[
            ME.activates(WOODLAND, BECOME),
            ME.targets(BEARS),
            ME.activates(CRYPT, 0),
            ME.targets_player(ME),
            Resolve,
            ME.has(Zone::Exile, BEARS, 1),
            Resolve,
            ME.controls(WOODLAND, 1),
            ME.controls(BEARS, 0),
        ]),
    Scenario::new("Three card types in a graveyard are too few for delirium")
        .interaction(&[BOLT])
        .battlefield(P0, FORESTS)
        .graveyard(P0, &[BEARS, ISLAND, BOLT])
        .hand(P0, &[ISLAND])
        .actions(&[ME.can_activate(WOODLAND, false)]),
];

/// The place of Likeness Looter's second ability among its own: after the one that draws a card.
const BECOME_X: u8 = 1;

/// "{X}: This creature becomes a copy of target creature card in your graveyard with mana value X,
/// except it has flying and this ability." The player announces X before the target
/// ([CR 602.2b]): "Those rules apply to activating an ability just as they apply to casting a
/// spell."
///
/// [CR 602.2b]: https://yawgatog.com/resources/magic-rules/#R6022b
const COPIES_WITH_X: &[Scenario] = &[
    Scenario::new("A copy of a creature card with mana value X has flying and outlasts the turn")
        .battlefield(P0, &[LOOTER, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[props::VANILLA.card])
        .graveyard(P0, &[BEARS])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            // 2 is the only X with a target.
            ME.activates(LOOTER, BECOME_X),
            ME.tapped(ISLAND, 2),
            Resolve,
            ME.controls(LOOTER, 0),
            ME.pt(BEARS, 2, 2),
            ME.has(Zone::Graveyard, BEARS, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
            advance_to(2, TurnStep::PrecombatMain),
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("A copy keeps the ability that made it one and becomes another card")
        .battlefield(P0, &[LOOTER, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .graveyard(P0, &[BEARS, props::COLORLESS_CREATURE.card])
        .actions(&[
            ME.activates(LOOTER, BECOME_X),
            ME.deciding(DecisionKind::X, 2),
            ME.x(2),
            Resolve,
            ME.controls(BEARS, 1),
            ME.activates_granted(BEARS, 0),
            ME.x(0),
            Resolve,
            ME.controls(BEARS, 0),
            ME.controls(props::COLORLESS_CREATURE.card, 1),
            ME.tapped(ISLAND, 2),
        ]),
    Scenario::new("The ability can't be activated when no X the player can pay has a target")
        .battlefield(P0, &[ISLAND])
        .permanents(P0, &[Permanent::new(LOOTER).tapped()])
        .graveyard(P0, &[BEARS])
        // A land to play, so that the player has something to decide.
        .hand(P0, &[ISLAND])
        .actions(&[ME.can_activate(LOOTER, false)]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(WOODLAND, COPIES), (LOOTER, COPIES_WITH_X)];
