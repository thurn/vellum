//! An activated ability that says "choose one that hasn't been chosen"
//! ([`vellum_card::ModeCount::ONE_UNCHOSEN`]).

use vellum_card::CounterKind::{Energy, Rad};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::{Counters, ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const BOWLS: &str = names::THREE_BOWLS_OF_PORRIDGE;
const KEY: &str = names::VOLTAIC_KEY;
const CREATURE: &str = props::GREEN_CREATURE.card;
const STIFLE: &str = names::STIFLE;
const WASTES: &str = names::WASTES;
const KIT: &str = names::SURVIVORS_MED_KIT;
/// In a hand of each game with rad counters, which the rules know only from a card that gives them.
const LAUNCHER: &str = names::NUKA_NUKE_LAUNCHER;
const PLAINS: &str = names::PLAINS;
const FLICKER: &str = names::FLICKER;
const GILDED_LIGHT: &str = names::GILDED_LIGHT;
const THREE_RAD: Counters = Counters {
    kind: Rad,
    count: 3,
};
const TWO_RAD: Counters = Counters {
    kind: Rad,
    count: 2,
};
const TWO_ENERGY: Counters = Counters {
    kind: Energy,
    count: 2,
};

/// Its controller chooses the mode printed at `index`, counted from 0.
const fn mode(index: u8) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Number { n: index as u64 })
}

/// A mode or a target with nothing else to choose is chosen without a question.
const UNCHOSEN: &[Scenario] = &[
    Scenario::new("A bowl eaten is not offered again")
        .interaction(&[KEY])
        .battlefield(P0, &[BOWLS, KEY, WASTES, WASTES, WASTES, WASTES, WASTES])
        .battlefield(P1, &[CREATURE])
        .actions(&[
            ME.activates(BOWLS, 0),
            ME.deciding(DecisionKind::Mode, 3),
            mode(1),
            Resolve,
            THEM.tapped(CREATURE, 1),
            ME.activates(KEY, 0),
            ME.targets(BOWLS),
            Resolve,
            ME.activates(BOWLS, 0),
            ME.deciding(DecisionKind::Mode, 2),
            mode(0),
            Resolve,
            THEM.has(Zone::Graveyard, CREATURE, 1),
        ]),
    Scenario::new("A bowl eaten on an earlier turn is not offered either")
        .battlefield(P0, &[BOWLS, WASTES, WASTES, props::VANILLA.card])
        .library(P0, &[WASTES; 3])
        .library(P1, &[WASTES; 3])
        .actions(&[
            ME.activates(BOWLS, 0),
            mode(1),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            ME.activates(BOWLS, 0),
            ME.deciding(DecisionKind::Mode, 2),
            mode(2),
            Resolve,
            ME.life(23),
        ]),
    // The mode was chosen as the ability was activated, whatever became of the ability.
    Scenario::new("A countered ability has used its mode, and no other has a target")
        .interaction(&[STIFLE, KEY])
        .battlefield(P0, &[BOWLS, KEY, WASTES, WASTES, WASTES, WASTES, WASTES])
        .battlefield(P1, &[names::ISLAND])
        .hand(P1, &[STIFLE])
        .actions(&[
            ME.activates(BOWLS, 0),
            ME.passes(),
            THEM.casts(STIFLE),
            Resolve,
            ME.controls(BOWLS, 1),
            ME.life(20),
            ME.activates(KEY, 0),
            ME.targets(BOWLS),
            Resolve,
            ME.tapped(BOWLS, 0),
            ME.can_activate(BOWLS, false),
        ]),
    Scenario::new("With the first two modes used only the third is left")
        .interaction(&[KEY])
        .battlefield(
            P0,
            &[
                BOWLS, KEY, KEY, WASTES, WASTES, WASTES, WASTES, WASTES, WASTES, WASTES, WASTES,
            ],
        )
        .battlefield(P1, &[props::VANILLA.card])
        .actions(&[
            ME.activates(BOWLS, 0),
            mode(1),
            Resolve,
            ME.activates(KEY, 0),
            ME.targets(BOWLS),
            Resolve,
            ME.activates(BOWLS, 0),
            mode(0),
            Resolve,
            ME.activates(KEY, 0),
            ME.targets(BOWLS),
            Resolve,
            ME.activates(BOWLS, 0),
            Resolve,
            ME.life(23),
            ME.has(Zone::Graveyard, BOWLS, 1),
        ]),
];

/// Survivor's Med Kit, whose last mode alone sacrifices it: "Target player loses all rad counters.
/// Sacrifice this artifact."
const MED_KIT: &[Scenario] = &[
    Scenario::new("A med kit is sacrificed by its last mode, which takes only rad counters")
        .interaction(&[KEY, LAUNCHER])
        .battlefield(P0, &[KIT, KEY, KEY, WASTES, WASTES, WASTES, WASTES, WASTES])
        .hand(P0, &[LAUNCHER])
        .library(P0, &[WASTES; 3])
        .player_counters(P0, &[TWO_RAD])
        .player_counters(P1, &[THREE_RAD, TWO_ENERGY])
        .actions(&[
            ME.activates(KIT, 0),
            ME.deciding(DecisionKind::Mode, 3),
            mode(0),
            Resolve,
            ME.has_cards(Zone::Hand, 2),
            ME.activates(KEY, 0),
            ME.targets(KIT),
            Resolve,
            ME.activates(KIT, 0),
            ME.deciding(DecisionKind::Mode, 2),
            mode(1),
            Resolve,
            ME.controls("Food Token", 1),
            ME.controls(KIT, 1),
            ME.activates(KEY, 0),
            ME.targets(KIT),
            Resolve,
            ME.activates(KIT, 0),
            ME.targets_player(THEM),
            Resolve,
            THEM.player_counters(Rad, 0),
            THEM.player_counters(Energy, 2),
            ME.player_counters(Rad, 2),
            ME.has(Zone::Graveyard, KIT, 1),
        ]),
    Scenario::new("A med kit's mode of an earlier turn stays used, and its Food can be eaten")
        .battlefield(P0, &[KIT, WASTES, WASTES, WASTES])
        .library(P0, &[WASTES; 3])
        .library(P1, &[WASTES; 3])
        .actions(&[
            ME.activates(KIT, 0),
            mode(1),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            ME.activates("Food Token", 0),
            Resolve,
            ME.life(23),
            THEM.life(20),
            ME.controls("Food Token", 0),
            ME.activates(KIT, 0),
            ME.deciding(DecisionKind::Mode, 2),
            mode(0),
            Resolve,
            ME.controls(KIT, 1),
        ]),
    // It is a new object, which remembers no mode (see CR 400.7).
    Scenario::new("A med kit that was exiled and returned offers every mode again")
        .interaction(&[FLICKER])
        .battlefield(P0, &[KIT, PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[FLICKER])
        .library(P0, &[WASTES; 3])
        .actions(&[
            ME.activates(KIT, 0),
            mode(0),
            Resolve,
            ME.has_cards(Zone::Hand, 2),
            ME.casts(FLICKER),
            ME.targets(KIT),
            Resolve,
            ME.activates(KIT, 0),
            ME.deciding(DecisionKind::Mode, 3),
            mode(0),
            Resolve,
            ME.has_cards(Zone::Hand, 2),
        ]),
    // With its only target illegal the ability doesn't resolve (see CR 608.2b).
    Scenario::new("A med kit is not sacrificed when its target can't be targeted any more")
        .interaction(&[GILDED_LIGHT, LAUNCHER])
        .battlefield(P0, &[KIT, WASTES])
        .hand(P0, &[LAUNCHER])
        .battlefield(P1, &[PLAINS, PLAINS])
        .hand(P1, &[GILDED_LIGHT])
        .player_counters(P1, &[THREE_RAD])
        .actions(&[
            ME.activates(KIT, 0),
            mode(2),
            ME.targets_player(THEM),
            stack(1),
            THEM.casts(GILDED_LIGHT),
            // The kit's controller can't respond, so the spell above the ability has resolved.
            stack(1),
            Resolve,
            stack(0),
            ME.controls(KIT, 1),
            THEM.player_counters(Rad, 3),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(BOWLS, UNCHOSEN), (KIT, MED_KIT)];
