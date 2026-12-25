//! What a permanent was dealt this turn: "the amount of damage dealt to it this turn"
//! ([`vellum_card::Amount::DamageTakenThisTurn`]), and "a permanent dealt damage" by the
//! instruction before ([`vellum_card::Objects::Those`]).

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone, state::CounterKind};
use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

pub const COLONY: &str = names::TANGLED_COLONY;
pub const TORCH: &str = names::TORCH_THE_TOWER;
const RAT: &str = "Rat Token";
const SORCERER: &str = names::PRODIGAL_SORCERER;
const HEALER: &str = names::SAMITE_HEALER;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const TURTLE: &str = names::ANCIENT_ADAMANTOISE;
const ELF: &str = names::GLISTENER_ELF;
const WALKER: &str = props::PLANESWALKER.card;
const BAUBLE: &str = names::MISHRAS_BAUBLE;
const BOLT: &str = names::LIGHTNING_BOLT;
const SHOCK: &str = names::SHOCK;
const MURDER: &str = names::MURDER;
const WARD: &str = props::REGENERATION.card;
const FLICKER: &str = names::FLICKER_OF_FATE;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

/// The dead creature is read as it last existed ([CR 608.2h]): "the effect uses the object's last
/// known information." Every damage it was dealt counts, past what was lethal and from every
/// source, whether or not it is still marked. An object that returned is a new one
/// ([CR 400.7]): it has "no memory of, or relation to, its previous existence."
///
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
pub const TOKENS_FOR_DAMAGE: &[Scenario] = &[
    Scenario::new("Tangled Colony counts the damage of two sources, past its toughness")
        .interaction(&[SORCERER, BOLT])
        .battlefield(P0, &[COLONY, SORCERER, MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.activates(SORCERER, 0),
            ME.targets(COLONY),
            Resolve,
            ME.casts(BOLT),
            ME.targets(COLONY),
            Resolve,
            stack(1),
            Resolve,
            ME.controls(RAT, 4),
        ]),
    Scenario::new("Tangled Colony counts no damage that was prevented")
        .interaction(&[HEALER, SHOCK, MURDER])
        .battlefield(P0, &[COLONY, HEALER, MOUNTAIN, MOUNTAIN, SWAMP, SWAMP])
        .hand(P0, &[SHOCK, MURDER])
        .actions(&[
            ME.activates(HEALER, 0),
            ME.targets(COLONY),
            Resolve,
            ME.casts(SHOCK),
            ME.targets(COLONY),
            Resolve,
            ME.controls(COLONY, 1),
            ME.casts(MURDER),
            ME.targets(COLONY),
            Resolve,
            Resolve,
            ME.controls(RAT, 1),
        ]),
    Scenario::new("Tangled Colony counts damage that regeneration removed")
        .interaction(&[SORCERER, SHOCK, MURDER])
        .battlefield(
            P0,
            &[COLONY, SORCERER, PLAINS, MOUNTAIN, MOUNTAIN, SWAMP, SWAMP],
        )
        .hand(P0, &[WARD, SHOCK, MURDER])
        .actions(&[
            ME.casts(WARD),
            ME.targets(COLONY),
            Resolve,
            ME.casts(SHOCK),
            ME.targets(COLONY),
            Resolve,
            ME.controls(COLONY, 1),
            ME.casts(MURDER),
            ME.targets(COLONY),
            Resolve,
            Resolve,
            ME.controls(RAT, 2),
        ]),
    Scenario::new("Tangled Colony counts combat damage dealt as -1/-1 counters")
        .interaction(&[ELF, SHOCK])
        .battlefield(P0, &[COLONY, MOUNTAIN])
        .battlefield(P1, &[ELF])
        .hand(P0, &[SHOCK])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(COLONY),
            ME.passes(),
            Action::choose(P1, DecisionKind::Blocker, ELF),
            advance_to(1, TurnStep::PostcombatMain),
            ME.counters(COLONY, CounterKind::MinusOne, 1),
            ME.casts(SHOCK),
            ME.targets(COLONY),
            Resolve,
            Resolve,
            ME.controls(RAT, 3),
        ]),
    Scenario::new("Tangled Colony that returned was dealt nothing")
        .interaction(&[SORCERER, FLICKER, MURDER])
        .battlefield(P0, &[COLONY, SORCERER, PLAINS, PLAINS, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[FLICKER, MURDER])
        .actions(&[
            ME.activates(SORCERER, 0),
            ME.targets(COLONY),
            Resolve,
            ME.casts(FLICKER),
            ME.targets(COLONY),
            Resolve,
            ME.casts(MURDER),
            ME.targets(COLONY),
            Resolve,
            Resolve,
            ME.has(Zone::Graveyard, COLONY, 1),
            ME.controls(RAT, 0),
        ]),
];

/// Only a permanent that was dealt some of the damage is exiled in place of dying, however it
/// would die later in the turn ([CR 615.1]): prevention effects "apply to damage and modify how
/// much damage, if any, is dealt". Damage dealt to another permanent instead was not dealt to the
/// target.
///
/// [CR 615.1]: https://yawgatog.com/resources/magic-rules/#R6151
pub const EXILED_IF_DAMAGED: &[Scenario] = &[
    Scenario::new("Torch the Tower exiles a creature that dies later in the turn")
        .interaction(&[SHOCK])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[GIANT, BEARS])
        .hand(P0, &[TORCH, SHOCK])
        .actions(&[
            ME.casts(TORCH),
            ME.targets(GIANT),
            Resolve,
            THEM.controls(GIANT, 1),
            ME.casts(SHOCK),
            ME.targets(GIANT),
            Resolve,
            THEM.has(Zone::Exile, GIANT, 1),
            THEM.has(Zone::Graveyard, GIANT, 0),
        ]),
    Scenario::new("Torch the Tower exiles nothing when all its damage was prevented")
        .interaction(&[HEALER, MURDER])
        .battlefield(
            P0,
            &[BEARS, HEALER, HEALER, MOUNTAIN, MOUNTAIN, SWAMP, SWAMP],
        )
        .hand(P0, &[TORCH, MURDER])
        .actions(&[
            ME.activates(HEALER, 0),
            ME.targets(BEARS),
            Resolve,
            ME.activates(HEALER, 0),
            ME.targets(BEARS),
            Resolve,
            ME.casts(TORCH),
            ME.targets(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            ME.casts(MURDER),
            ME.targets(BEARS),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Exile, BEARS, 0),
        ]),
    Scenario::new(
        "Torch the Tower doesn't exile a target whose damage another permanent was dealt",
    )
    .interaction(&[TURTLE, MURDER])
    .battlefield(P0, &[MOUNTAIN, MOUNTAIN, SWAMP, SWAMP])
    .battlefield(P1, &[TURTLE, BEARS])
    .hand(P0, &[TORCH, MURDER])
    .actions(&[
        ME.casts(TORCH),
        ME.targets(BEARS),
        Resolve,
        THEM.controls(BEARS, 1),
        ME.casts(MURDER),
        ME.targets(BEARS),
        Resolve,
        THEM.has(Zone::Graveyard, BEARS, 1),
        THEM.has(Zone::Exile, BEARS, 0),
    ]),
    Scenario::new("Torch the Tower, bargained, deals a planeswalker 3 damage and exiles it")
        .interaction(&[BAUBLE])
        .battlefield(P0, &[MOUNTAIN, BAUBLE])
        .battlefield(P1, &[WALKER, BEARS])
        .hand(P0, &[TORCH])
        .library(P0, &[GIANT, PLAINS])
        .actions(&[
            Action::Cast {
                player: P0,
                card: TORCH,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            ME.targets(WALKER),
            Resolve,
            ME.picks_up_to(GIANT),
            ME.library_top(&[PLAINS, GIANT]),
            THEM.has(Zone::Exile, WALKER, 1),
            THEM.has(Zone::Graveyard, WALKER, 0),
            ME.has(Zone::Graveyard, BAUBLE, 1),
        ]),
];
