//! Spells of some colors that can't target a creature, and an ability that costs the mana value of
//! the card it copies:
//! - Fiendslayer Paladin can't be the target of black or red spells opponents control ([CR 115.1a],
//!   [CR 115.1b]). Other spells, abilities of black and red sources, and its controller's own
//!   spells can target it.
//! - Elite Arcanist's X is the mana value of the card exiled with it ([CR 107.3c]), 0 with none, or
//!   the sum of several ([CR 607.3]). The copy is cast for no mana, so its own X is 0 ([CR 107.3b]).
//!
//! [CR 107.3b]: https://yawgatog.com/resources/magic-rules/#R1073b
//! [CR 107.3c]: https://yawgatog.com/resources/magic-rules/#R1073c
//! [CR 115.1a]: https://yawgatog.com/resources/magic-rules/#R1151a
//! [CR 115.1b]: https://yawgatog.com/resources/magic-rules/#R1151b
//! [CR 607.3]: https://yawgatog.com/resources/magic-rules/#R6073

use vellum_engine::DecisionKind;
use vellum_scenario::prelude::{ME, P0, P1, P2, Resolve, Scenario, THEM, TurnStep, Zone, stack};
use vellum_scenario::{Action, Assertion, Permanent};
use vellum_scenario_types::{Player, advance_to};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use super::opponent_rules::castable;
use crate::names;

const PALADIN: &str = names::FIENDSLAYER_PALADIN;
const ARCANIST: &str = names::ELITE_ARCANIST;

/// "{T}: Destroy target tapped creature", of a black creature.
const ASSASSIN: &str = names::ROYAL_ASSASSIN;
const BOLT: &str = names::LIGHTNING_BOLT;
/// "Counter target spell."
const CANCEL: &str = names::CANCEL;
/// Black and red.
const DREADBORE: &str = names::DREADBORE;
/// {2}{U}{R} with both halves together. Ice taps a permanent and draws a card.
const FIRE_ICE: &str = names::FIRE_ICE;
/// "Volcanic Geyser deals X damage to any target", for {X}{R}{R}.
const GEYSER: &str = names::VOLCANIC_GEYSER;
/// "Scry 1. Draw a card", for {U}.
const OPT: &str = names::OPT;
const PANHARMONICON: &str = names::PANHARMONICON;
/// "Destroy target artifact or creature", black and green.
const PUTREFY: &str = names::PUTREFY;
/// {1}{R}: 3 damage to any target.
const SPEAR: &str = names::SEARING_SPEAR;
const SWORDS: &str = names::SWORDS_TO_PLOWSHARES;

const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

const THIRD: Player = Player(P2);

const PALADIN_SCENARIOS: &[Scenario] = &[
    Scenario::new("an opponent's black and red spells can't target Fiendslayer Paladin")
        .interaction(&[DREADBORE, PUTREFY, SWORDS])
        .battlefield(P0, &[SWAMP, MOUNTAIN, FOREST, PLAINS])
        .hand(P0, &[DREADBORE, PUTREFY, SWORDS])
        .battlefield(P1, &[PALADIN])
        .actions(&[
            castable(ME, Zone::Hand, DREADBORE, false),
            castable(ME, Zone::Hand, PUTREFY, false),
            ME.casts(SWORDS),
            Resolve,
            THEM.has(Zone::Exile, PALADIN, 1),
            THEM.life(22),
        ]),
    Scenario::new("an ability of an opponent's black creature can target Fiendslayer Paladin")
        .interaction(&[ASSASSIN])
        .battlefield(P0, &[ASSASSIN])
        .permanents(P1, &[Permanent::new(PALADIN).tapped()])
        .actions(&[
            ME.activates(ASSASSIN, 0),
            Resolve,
            THEM.has(Zone::Graveyard, PALADIN, 1),
        ]),
    Scenario::new("a red spell of its controller can target Fiendslayer Paladin")
        .interaction(&[BOLT])
        .battlefield(P0, &[PALADIN, MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(PALADIN),
            Resolve,
            ME.has(Zone::Graveyard, PALADIN, 1),
        ]),
    POD.titled("each opponent's red spells can't target Fiendslayer Paladin")
        .interaction(&[DREADBORE, SWORDS, ADELINE, URZA, REKI])
        .at(3, P2, TurnStep::PrecombatMain)
        .battlefield(P2, &[SWAMP, MOUNTAIN, PLAINS])
        .hand(P2, &[DREADBORE, SWORDS])
        .battlefield(P1, &[PALADIN])
        .actions(&[
            castable(THIRD, Zone::Hand, DREADBORE, false),
            THIRD.casts(SWORDS),
            Resolve,
            THEM.controls(PALADIN, 0),
        ]),
];

/// Taps Elite Arcanist to copy the exiled card. Its trigger is ability 0.
const COPY: Action = ME.activates(ARCANIST, 1);

/// How many lands of player 0 are tapped.
const fn paid(count: u8) -> Action {
    Action::assert(Assertion::TappedMana { player: P0, count })
}

/// Casts the copy of `card` that the resolving ability offers.
const fn offered(card: &'static str) -> Action {
    ME.chooses(DecisionKind::CastOffer, card)
}

const ARCANIST_SCENARIOS: &[Scenario] = &[
    Scenario::new("Elite Arcanist copies the card it exiled on two turns, for its mana value")
        .interaction(&[SPEAR])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[ARCANIST, SPEAR])
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 6])
        .actions(&[
            ME.casts(ARCANIST),
            Resolve,
            Resolve,
            ME.yes(),
            ME.has(Zone::Exile, SPEAR, 1),
            advance_to(3, TurnStep::PrecombatMain),
            COPY,
            paid(2),
            Resolve,
            offered(SPEAR),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.has(Zone::Exile, SPEAR, 1),
            advance_to(5, TurnStep::PrecombatMain),
            COPY,
            paid(2),
            Resolve,
            offered(SPEAR),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(14),
            paid(2),
        ]),
    Scenario::new("Elite Arcanist can't be activated with less mana than the exiled card's value")
        .interaction(&[SPEAR, OPT])
        .battlefield(P0, &[ISLAND])
        // It can be cast, so there is something to do.
        .hand(P0, &[OPT])
        .permanents(P0, &[Permanent::new(ARCANIST).exiled_with(&[SPEAR])])
        .actions(&[ME.can_activate(ARCANIST, false)]),
    Scenario::new("Elite Arcanist with no exiled card costs nothing and does nothing")
        .battlefield(P0, &[ARCANIST])
        // A land to play: an activation that does nothing does not earn priority on its own.
        .hand(P0, &[ISLAND])
        .actions(&[
            COPY,
            stack(1),
            Resolve,
            stack(0),
            ME.tapped(ARCANIST, 1),
            ME.has_cards(Zone::Exile, 0),
        ]),
    Scenario::new("the X of a card Elite Arcanist copies is 0")
        .interaction(&[GEYSER])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .permanents(P0, &[Permanent::new(ARCANIST).exiled_with(&[GEYSER])])
        .actions(&[
            COPY,
            paid(2),
            Resolve,
            offered(GEYSER),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(20),
            paid(2),
        ]),
    Scenario::new("Elite Arcanist pays for both halves of a split card and casts one")
        .interaction(&[FIRE_ICE])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .permanents(P0, &[Permanent::new(ARCANIST).exiled_with(&[FIRE_ICE])])
        .actions(&[COPY, paid(4)]),
    // Player 1 responds to nothing: with no spell to target, the exiled Cancel can't be cast.
    Scenario::new("a copy with no legal target is not cast")
        .interaction(&[CANCEL])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .permanents(P0, &[Permanent::new(ARCANIST).exiled_with(&[CANCEL])])
        .actions(&[
            COPY,
            paid(3),
            Resolve,
            stack(0),
            ME.has(Zone::Exile, CANCEL, 1),
        ]),
    Scenario::new("two cards exiled with Elite Arcanist cost their total and are both copied")
        .interaction(&[PANHARMONICON, SPEAR, BOLT])
        .battlefield(P0, &[PANHARMONICON, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[ARCANIST, SPEAR, BOLT])
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 6])
        .actions(&[
            ME.casts(ARCANIST),
            Resolve,
            Resolve,
            ME.yes(),
            ME.picks(SPEAR),
            Resolve,
            ME.yes(),
            ME.has_cards(Zone::Exile, 2),
            advance_to(3, TurnStep::PrecombatMain),
            COPY,
            paid(3),
            Resolve,
            offered(SPEAR),
            ME.targets_player(THEM),
            offered(BOLT),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(14),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(PALADIN, PALADIN_SCENARIOS), (ARCANIST, ARCANIST_SCENARIOS)];
