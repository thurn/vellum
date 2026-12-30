//! The first tokens of each of a player's turns made copies of a creature they choose
//! ([`vellum_card::Rewrite::FirstTokensAsChosenCopies`]), an ability that costs less if all of its
//! targets are of one kind ([`vellum_card::Ability::costs_less_if_all_targets`]), and triggers that
//! damage to a creature you control has trigger again
//! ([`vellum_card::TriggerCause::DamageToYourCreature`]).

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, stack};

use crate::{names, props};

const ESIX: &str = names::ESIX_FRACTAL_BLOOM;
const WAYTA: &str = names::WAYTA_TRAINER_PRODIGY;

/// {1}{W}, an instant: "Create two 1/1 white Soldier creature tokens."
const RAISE: &str = names::RAISE_THE_ALARM;
const SOLDIER: &str = "Soldier Token";
/// "If an effect would create one or more tokens under your control, it creates twice that many of
/// those tokens instead."
const LIVES: &str = names::PARALLEL_LIVES;
/// 4/5: "Whenever this creature is dealt damage, draw a card."
const RAPTOR: &str = names::RIPJAW_RAPTOR;
/// 2/2: "Whenever you gain life, put a +1/+1 counter on this creature."
const PRIDEMATE: &str = names::AJANIS_PRIDEMATE;
/// 2/1 with lifelink.
const VAMPIRE: &str = names::CHILD_OF_NIGHT;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const UNSUMMON: &str = names::UNSUMMON;
/// "The 'legend rule' doesn't apply."
const GALLERY: &str = names::MIRROR_GALLERY;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;

/// "The first time you would create one or more tokens during each of your turns, you may instead
/// choose a creature other than Esix and create that many tokens that are copies of that creature."
const COPIES: &[Scenario] = &[
    // The whole event is copies, and the second event of the turn is not replaced.
    Scenario::new("Esix makes the first tokens of the turn copies of an opponent's creature")
        .interaction(&[RAISE])
        .hand(P0, &[RAISE, RAISE])
        .battlefield(P0, &[ESIX, PLAINS, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[BEARS, GIANT])
        .actions(&[
            ME.casts(RAISE),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.controls(BEARS, 2),
            ME.controls(SOLDIER, 0),
            ME.casts(RAISE),
            Resolve,
            ME.controls(BEARS, 2),
            ME.controls(SOLDIER, 2),
        ]),
    Scenario::new("Declining Esix's copies uses up the first tokens of the turn")
        .interaction(&[RAISE])
        .hand(P0, &[RAISE, RAISE])
        .battlefield(P0, &[ESIX, PLAINS, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(RAISE),
            Resolve,
            ME.done_picking(),
            ME.controls(SOLDIER, 2),
            ME.casts(RAISE),
            Resolve,
            ME.controls(BEARS, 0),
            ME.controls(SOLDIER, 4),
        ]),
    Scenario::new("Esix leaves tokens created on another player's turn as they are")
        .interaction(&[RAISE])
        .at(2, P1, TurnStep::PrecombatMain)
        .hand(P0, &[RAISE])
        .battlefield(P0, &[ESIX, PLAINS, PLAINS])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(RAISE),
            ME.controls(BEARS, 0),
            ME.controls(SOLDIER, 2),
        ]),
    Scenario::new("Esix can't be chosen for its own copies")
        .interaction(&[RAISE])
        .hand(P0, &[RAISE])
        .battlefield(P0, &[ESIX, PLAINS, PLAINS])
        .actions(&[
            ME.casts(RAISE),
            Resolve,
            stack(0),
            ME.controls(ESIX, 1),
            ME.controls(SOLDIER, 2),
        ]),
    // The number is what another replacement effect makes it.
    Scenario::new("Esix's copies are doubled as the tokens they replace would be")
        .interaction(&[RAISE, LIVES])
        .hand(P0, &[RAISE])
        .battlefield(P0, &[ESIX, LIVES, BEARS, PLAINS, PLAINS])
        .actions(&[
            ME.casts(RAISE),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.controls(BEARS, 5),
            ME.controls(SOLDIER, 0),
        ]),
    Scenario::new("Esix copies a creature of either opponent in a three-seat game")
        .seats(3)
        .interaction(&[RAISE])
        .hand(P0, &[RAISE])
        .battlefield(P0, &[ESIX, PLAINS, PLAINS])
        .battlefield(P1, &[BEARS])
        .battlefield(P2, &[GIANT])
        .actions(&[
            ME.casts(RAISE),
            Resolve,
            ME.picks_up_to(GIANT),
            ME.controls(GIANT, 2),
        ]),
];

/// "This ability costs {2} less to activate if it targets two creatures you control."
const FIGHTS: &[Scenario] = &[
    // One Forest pays, and the damage to the Raptor has its ability trigger twice.
    Scenario::new("Wayta has two creatures you control fight for {G}")
        .interaction(&[RAPTOR])
        .battlefield(P0, &[WAYTA, RAPTOR, BEARS, FOREST])
        .library(P0, &[PLAINS; 4])
        .actions(&[
            ME.activates(WAYTA, 0),
            ME.targets(RAPTOR),
            ME.targets(BEARS),
            ME.tapped(FOREST, 1),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            stack(2),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, PLAINS, 2),
        ]),
    Scenario::new("Wayta's fight with an opponent's creature costs its full price")
        .interaction(&[RAPTOR])
        .battlefield(P0, &[WAYTA, RAPTOR, FOREST, FOREST, FOREST])
        .battlefield(P1, &[BEARS])
        .library(P0, &[PLAINS; 4])
        .actions(&[
            ME.activates(WAYTA, 0),
            ME.targets(RAPTOR),
            ME.targets(BEARS),
            ME.tapped(FOREST, 3),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            stack(2),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, PLAINS, 2),
        ]),
    // Wayta is the only creature you control, so one of the two targets is an opponent's.
    Scenario::new("Wayta can't have an opponent's creature fight for {G}")
        .hand(P0, &[props::REGENERATION.card])
        .battlefield(P0, &[WAYTA, FOREST, PLAINS])
        .battlefield(P1, &[BEARS, GIANT])
        .actions(&[ME.can_activate(WAYTA, false)]),
    // Wayta and the Bears are the other creatures you control, and the Giant costs {2} more.
    Scenario::new("With one Forest Wayta's second target is a creature you control")
        .interaction(&[RAPTOR])
        .battlefield(P0, &[WAYTA, RAPTOR, BEARS, FOREST])
        .battlefield(P1, &[GIANT])
        .library(P0, &[PLAINS; 4])
        .actions(&[
            ME.activates(WAYTA, 0),
            ME.targets(RAPTOR),
            ME.deciding(DecisionKind::Target, 2),
            ME.targets(BEARS),
            ME.tapped(FOREST, 1),
        ]),
    // The price is found once, as the ability is activated.
    Scenario::new("Wayta's ability does nothing once one of its targets has left")
        .interaction(&[RAPTOR, UNSUMMON])
        .battlefield(P0, &[WAYTA, RAPTOR, BEARS, FOREST])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[UNSUMMON])
        .actions(&[
            ME.activates(WAYTA, 0),
            ME.targets(RAPTOR),
            ME.targets(BEARS),
            THEM.casts(UNSUMMON),
            THEM.targets(BEARS),
            Resolve,
            stack(0),
            ME.has(Zone::Hand, BEARS, 1),
            ME.tapped(FOREST, 1),
        ]),
];

/// "If a creature you control being dealt damage causes a triggered ability of a permanent you
/// control to trigger, that ability triggers an additional time."
const DAMAGED: &[Scenario] = &[
    Scenario::new("Wayta leaves the ability of an opponent's damaged creature alone")
        .interaction(&[RAPTOR])
        .battlefield(P0, &[WAYTA, BEARS, FOREST, FOREST, FOREST])
        .battlefield(P1, &[RAPTOR])
        .library(P1, &[PLAINS; 4])
        .actions(&[
            ME.activates(WAYTA, 0),
            ME.targets(BEARS),
            ME.targets(RAPTOR),
            Resolve,
            stack(1),
            Resolve,
            THEM.has(Zone::Hand, PLAINS, 1),
        ]),
    // Life gained from lifelink is a result of the damage.
    Scenario::new("Wayta leaves an ability that lifelink has trigger alone")
        .interaction(&[VAMPIRE, PRIDEMATE])
        .battlefield(P0, &[WAYTA, VAMPIRE, PRIDEMATE, BEARS, FOREST])
        .actions(&[
            ME.activates(WAYTA, 0),
            ME.targets(VAMPIRE),
            ME.targets(BEARS),
            Resolve,
            stack(1),
            Resolve,
            ME.counters(PRIDEMATE, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("Two of Wayta have an ability trigger three times")
        .interaction(&[RAPTOR, GALLERY])
        .battlefield(P0, &[WAYTA, WAYTA, GALLERY, RAPTOR, BEARS, FOREST])
        .library(P0, &[PLAINS; 5])
        .actions(&[
            ME.activates(WAYTA, 0),
            ME.targets(RAPTOR),
            ME.targets(BEARS),
            Resolve,
            stack(3),
        ]),
    Scenario::new("Wayta fights a creature of the second of two opponents")
        .seats(3)
        .interaction(&[RAPTOR])
        .battlefield(P0, &[WAYTA, RAPTOR, FOREST, FOREST, FOREST])
        .battlefield(P1, &[GIANT])
        .battlefield(P2, &[BEARS])
        .library(P0, &[PLAINS; 4])
        .actions(&[
            ME.activates(WAYTA, 0),
            ME.targets(RAPTOR),
            ME.targets(BEARS),
            ME.tapped(FOREST, 3),
            Resolve,
            Player(P2).has(Zone::Graveyard, BEARS, 1),
            Resolve,
            ME.has(Zone::Hand, PLAINS, 2),
        ]),
];

pub(super) const BY_CARD: &[(&str, &[Scenario])] =
    &[(ESIX, COPIES), (WAYTA, FIGHTS), (WAYTA, DAMAGED)];
