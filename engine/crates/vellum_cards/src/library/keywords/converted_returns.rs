//! A permanent that dies and returns converted ([CR 712.11a]), and a delayed trigger on the
//! creature chosen for bolster that converts the permanent that made it ([CR 701.28f]).
//!
//! [CR 701.28f]: https://yawgatog.com/resources/magic-rules/#R70128f
//! [CR 712.11a]: https://yawgatog.com/resources/magic-rules/#R71211a

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;

const HERO: &str = names::OPTIMUS_PRIME_HERO;
const LEADER: &str = names::OPTIMUS_PRIME_AUTOBOT_LEADER;
const HUMAN: &str = names::GLORY_SEEKER;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;

/// Optimus Prime on the battlefield with its back face up.
const CONVERTED: Permanent = Permanent::new(HERO).transformed();

/// "If a spell or ability puts a double-faced card onto the battlefield 'transformed' or
/// 'converted,' it enters the battlefield with its back face up." ([CR 712.11a]) A card that isn't
/// double-faced "stays in its current zone", and a token that has left the battlefield can't come
/// back.
///
/// [CR 712.11a]: https://yawgatog.com/resources/magic-rules/#R71211a
const RETURNS: &[Scenario] = &[
    Scenario::new("a permanent cast for its mana cost dies and returns converted")
        .interaction(&[names::MURDER])
        .battlefield(
            P0,
            &[
                PLAINS, ISLAND, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, SWAMP, SWAMP, SWAMP,
            ],
        )
        .hand(P0, &[HERO, names::MURDER])
        .actions(&[
            ME.casts(HERO),
            Resolve,
            ME.controls(HERO, 1),
            ME.casts(names::MURDER),
            Resolve,
            ME.has(Zone::Graveyard, HERO, 1),
            Resolve,
            ME.has(Zone::Graveyard, HERO, 0),
            ME.controls(LEADER, 1),
            ME.creature(LEADER, true),
            ME.pt(LEADER, 6, 8),
        ]),
    Scenario::new("a stolen permanent that dies returns converted under its owner's control")
        .interaction(&[names::HIJACK, names::MURDER])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[names::HIJACK, names::MURDER])
        .battlefield(P1, &[HERO])
        .actions(&[
            ME.casts(names::HIJACK),
            Resolve,
            ME.controls(HERO, 1),
            ME.casts(names::MURDER),
            Resolve,
            Resolve,
            THEM.controls(LEADER, 1),
            THEM.creature(LEADER, false),
        ]),
    Scenario::new("a card that isn't double-faced stays in the graveyard")
        .interaction(&[names::CLONE, names::VILLAGE_RITES])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, SWAMP])
        .hand(P0, &[names::CLONE, names::VILLAGE_RITES])
        .battlefield(P1, &[HERO])
        .actions(&[
            ME.casts(names::CLONE),
            Resolve,
            ME.picks_up_to(HERO),
            ME.controls(HERO, 1),
            ME.casts(names::VILLAGE_RITES),
            stack(2),
            Resolve,
            ME.controls(LEADER, 0),
            ME.has(Zone::Graveyard, names::CLONE, 1),
        ]),
];

/// "Whenever you attack, bolster 2. The chosen creature gains trample until end of turn. When that
/// creature deals combat damage to a player this turn, convert" the Vehicle. The delayed ability
/// converts its source only if that "hasn't transformed or converted since that delayed triggered
/// ability was created" ([CR 701.28f]).
///
/// [CR 701.28f]: https://yawgatog.com/resources/magic-rules/#R70128f
const CONVERTS: &[Scenario] = &[
    Scenario::new(
        "the creature chosen for bolster tramples over a blocker and converts the Vehicle",
    )
    .interaction(&[HUMAN, GIANT])
    .permanents(
        P0,
        &[CONVERTED, Permanent::new(HUMAN), Permanent::new(BEARS)],
    )
    .battlefield(P1, &[GIANT])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(HUMAN),
        ME.done_attacking(),
        Resolve,
        ME.picks(HUMAN),
        ME.pt(HUMAN, 4, 4),
        ME.counters(BEARS, CounterKind::PlusOne, 0),
        Action::choose(P1, DecisionKind::Blocker, GIANT),
        advance_to(1, TurnStep::EndOfCombat),
        THEM.life(19),
        ME.controls(HERO, 1),
    ]),
    Scenario::new("damage by a creature that wasn't chosen for bolster converts nothing")
        .interaction(&[HUMAN])
        .permanents(
            P0,
            &[CONVERTED, Permanent::new(HUMAN), Permanent::new(BEARS)],
        )
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(HUMAN),
            ME.done_attacking(),
            Resolve,
            ME.picks(BEARS),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(18),
            ME.controls(LEADER, 1),
        ]),
    Scenario::new("two delayed triggers waiting at once convert the Vehicle only once")
        .interaction(&[HUMAN, GIANT, names::STRIONIC_RESONATOR])
        .permanents(
            P0,
            &[
                CONVERTED,
                Permanent::new(HUMAN),
                Permanent::new(GIANT),
                Permanent::new(names::STRIONIC_RESONATOR),
                Permanent::new(PLAINS),
                Permanent::new(PLAINS),
            ],
        )
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(HUMAN),
            ME.attacks_with(GIANT),
            ME.done_attacking(),
            ME.activates(names::STRIONIC_RESONATOR, 0),
            Resolve,
            Resolve,
            ME.pt(HUMAN, 4, 4),
            Resolve,
            ME.pt(GIANT, 5, 5),
            ME.passes(),
            ME.chooses(DecisionKind::TriggerOrder, LEADER),
            stack(2),
            Resolve,
            ME.controls(HERO, 1),
            Resolve,
            THEM.life(11),
            ME.controls(HERO, 1),
        ]),
    Scenario::new("a Vehicle that left and returned before the damage isn't converted")
        .interaction(&[HUMAN, names::CLOUDSHIFT])
        .hand(P0, &[names::CLOUDSHIFT])
        .permanents(
            P0,
            &[CONVERTED, Permanent::new(HUMAN), Permanent::new(PLAINS)],
        )
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(HUMAN),
            ME.done_attacking(),
            Resolve,
            ME.casts(names::CLOUDSHIFT),
            ME.targets(LEADER),
            Resolve,
            ME.controls(HERO, 1),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(16),
            ME.controls(HERO, 1),
        ]),
    Scenario::new("a Vehicle whose control changed before the damage is still converted")
        .interaction(&[HUMAN, names::WORD_OF_SEIZING])
        .hand(P1, &[names::WORD_OF_SEIZING])
        .battlefield(P1, &[MOUNTAIN; 5])
        .permanents(P0, &[CONVERTED, Permanent::new(HUMAN)])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(HUMAN),
            ME.done_attacking(),
            Resolve,
            ME.passes(),
            THEM.casts(names::WORD_OF_SEIZING),
            THEM.targets(LEADER),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(16),
            THEM.controls(HERO, 1),
        ]),
    Scenario::new("a stolen Vehicle that is bolstered itself converts for its new controller")
        .interaction(&[names::HIJACK])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[names::HIJACK])
        .permanents(P1, &[CONVERTED])
        .actions(&[
            ME.casts(names::HIJACK),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(LEADER),
            Resolve,
            ME.pt(LEADER, 8, 10),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(12),
            ME.controls(HERO, 1),
            ME.counters(HERO, CounterKind::PlusOne, 2),
            advance_to(2, TurnStep::Upkeep),
            THEM.controls(HERO, 1),
        ]),
    Scenario::new("a card cast converted for its own cost enters as the Vehicle")
        .battlefield(P0, &[PLAINS, ISLAND, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[HERO])
        .actions(&[
            Action::Cast {
                player: P0,
                card: HERO,
                face: FaceIx::BACK,
                costs: Castings::only(0),
            },
            Resolve,
            ME.controls(LEADER, 1),
            ME.pt(LEADER, 6, 8),
            advance_to(2, TurnStep::Upkeep),
            ME.creature(LEADER, false),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(HERO, RETURNS), (HERO, CONVERTS)];
