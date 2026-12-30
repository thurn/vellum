//! Time travel done more than once by one ability, and suspend given to cards before it, on The
//! Tenth Doctor, The Wedding of River Song and The Parting of the Ways. Each time travel is
//! carried out on its own (see CR 701.56a), so what may be picked is read again for each, and the
//! abilities that trigger on a last time counter wait until the whole ability has resolved
//! (see CR 603.3).

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Pick, Player, Resolve, THEM, advance_to, stack};

use vellum_card_shared::props::Prop;

use crate::names;

const DOCTOR: &str = names::THE_TENTH_DOCTOR;
const WEDDING: &str = names::THE_WEDDING_OF_RIVER_SONG;
const PARTING: &str = names::THE_PARTING_OF_THE_WAYS;
/// A creature whose time counters do nothing by themselves.
const BEARER: &str = Prop::Vanilla;
/// A 3/3 with vanishing that deals 1 damage as it enters and as it leaves.
const MARAUDERS: &str = names::KELDON_MARAUDERS;
/// A sorcery with "Suspend 1—{R}" that deals 3 damage. Its mana value is 3.
const RIFT_BOLT: &str = names::RIFT_BOLT;
const ACT_OF_TREASON: &str = names::ACT_OF_TREASON;
const HILL_GIANT: &str = names::HILL_GIANT;
/// A creature of mana value 1 without suspend.
const LIONS: &str = names::SAVANNAH_LIONS;
/// A creature of mana value 0 without suspend.
const MEMNITE: &str = names::MEMNITE;
const MIND_STONE: &str = names::MIND_STONE;
const SOL_RING: &str = names::SOL_RING;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const TIME: CounterKind = CounterKind::Time;

const PUT: Action = ME.answers(DecisionKind::YesNo, Pick::Yes);
const REMOVE: Action = ME.answers(DecisionKind::YesNo, Pick::No);

const LAND: Permanent = Permanent::new(MOUNTAIN);

/// The Tenth Doctor and the lands for its second ability, then `more`, for the first player.
const fn doctor_and(more: [Permanent; 4]) -> [Permanent; 12] {
    let mut all = [LAND; 12];
    all[7] = Permanent::new(DOCTOR);
    let mut n = 0;
    while n < 4 {
        all[8 + n] = more[n];
        n += 1;
    }
    all
}

const THREE_TIMES: &[Scenario] = &[
    Scenario::new("The Tenth Doctor's second time travel skips a card whose last counter is gone")
        .interaction(&[RIFT_BOLT])
        .permanents(
            P0,
            &doctor_and([Permanent::new(BEARER).counters(TIME, 2), LAND, LAND, LAND]),
        )
        .hand(P0, &[RIFT_BOLT])
        .actions(&[
            ME.activates(RIFT_BOLT, 1),
            ME.activates(DOCTOR, 1),
            Resolve,
            ME.picks_up_to(BEARER),
            ME.picks_up_to(RIFT_BOLT),
            PUT,
            REMOVE,
            // Rift Bolt is no longer suspended, so the creature is all there is to pick, and
            // picking it ends the choice.
            ME.picks_up_to(BEARER),
            PUT,
            ME.picks_up_to(BEARER),
            PUT,
            ME.counters(BEARER, TIME, 5),
            stack(1),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, RIFT_BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
        ]),
    Scenario::new("The Tenth Doctor may choose nothing the first time and a permanent the next")
        .permanents(
            P0,
            &doctor_and([Permanent::new(BEARER).counters(TIME, 2), LAND, LAND, LAND]),
        )
        .actions(&[
            ME.activates(DOCTOR, 1),
            Resolve,
            ME.done_picking(),
            ME.picks_up_to(BEARER),
            REMOVE,
            ME.picks_up_to(BEARER),
            REMOVE,
            ME.counters(BEARER, TIME, 0),
            stack(0),
        ]),
    Scenario::new("Last counters taken by two time travels trigger after the third")
        .interaction(&[ACT_OF_TREASON, MARAUDERS, RIFT_BOLT])
        .permanents(P0, &doctor_and([LAND, LAND, LAND, LAND]))
        .permanents(P1, &[Permanent::new(MARAUDERS).counters(TIME, 2)])
        .hand(P0, &[ACT_OF_TREASON, RIFT_BOLT])
        .actions(&[
            ME.activates(RIFT_BOLT, 1),
            ME.casts(ACT_OF_TREASON),
            ME.targets(MARAUDERS),
            Resolve,
            ME.activates(DOCTOR, 1),
            Resolve,
            ME.picks_up_to(RIFT_BOLT),
            ME.picks_up_to(MARAUDERS),
            REMOVE,
            REMOVE,
            ME.picks_up_to(MARAUDERS),
            REMOVE,
            // Nothing is left for the third. Both abilities are the thief's, and Rift Bolt's goes
            // on the stack first.
            ME.answers(
                DecisionKind::TriggerOrder,
                Pick::Trigger {
                    card: RIFT_BOLT,
                    ability: 3,
                },
            ),
            stack(2),
            Resolve,
            THEM.has(Zone::Graveyard, MARAUDERS, 1),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(19),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, RIFT_BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(16),
        ]),
];

const ATTACKS: &[Scenario] = &[
    Scenario::new("The Tenth Doctor suspends the first nonland card for three as you attack")
        .permanents(P0, &doctor_and([LAND; 4]))
        .library(P0, &[ISLAND, HILL_GIANT, MEMNITE])
        .actions(&[
            ME.passes(),
            ME.attacks_with(DOCTOR),
            ME.has(Zone::Exile, ISLAND, 1),
            ME.has(Zone::Exile, HILL_GIANT, 1),
            ME.has(Zone::Library, MEMNITE, 1),
            advance_to(1, TurnStep::PostcombatMain),
            ME.activates(DOCTOR, 1),
            Resolve,
            ME.picks_up_to(HILL_GIANT),
            REMOVE,
            ME.picks_up_to(HILL_GIANT),
            REMOVE,
            ME.picks_up_to(HILL_GIANT),
            REMOVE,
            stack(1),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, HILL_GIANT),
            Resolve,
            ME.controls(HILL_GIANT, 1),
        ]),
    Scenario::new("The Tenth Doctor exiles a library of lands and suspends nothing")
        .battlefield(P0, &[DOCTOR])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.attacks_with(DOCTOR),
            ME.has(Zone::Exile, ISLAND, 2),
            ME.has_cards(Zone::Library, 0),
            stack(0),
        ]),
];

const BOTH_SUSPEND: &[Scenario] = &[
    Scenario::new("The Wedding of River Song suspends a card of each player's, caster first")
        .interaction(&[LIONS])
        .battlefield(P0, &[PLAINS; 3])
        .hand(P0, &[WEDDING, HILL_GIANT, LIONS])
        .hand(P1, &[LIONS])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            ME.casts(WEDDING),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 2),
            ME.picks_up_to(LIONS),
            THEM.has(Zone::Hand, ISLAND, 2),
            THEM.picks_up_to(LIONS),
            // Only the caster time travels, and only their own suspended card is offered.
            ME.picks_up_to(LIONS),
            REMOVE,
            ME.has(Zone::Hand, HILL_GIANT, 1),
            stack(1),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, LIONS),
            Resolve,
            ME.controls(LIONS, 1),
            // The opponent's card kept its one counter until its owner's upkeep.
            THEM.has(Zone::Exile, LIONS, 1),
            // Cast from suspend, the creature has haste, so there is an attack to pass over.
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::Upkeep),
            Resolve,
            Resolve,
            THEM.chooses(DecisionKind::CastOffer, LIONS),
            Resolve,
            THEM.controls(LIONS, 1),
        ]),
    Scenario::new("A card The Wedding of River Song exiles with mana value 0 is not suspended")
        .interaction(&[MEMNITE])
        .battlefield(P0, &[PLAINS; 3])
        .hand(P0, &[WEDDING, MEMNITE])
        .hand(P1, &[LIONS])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            ME.casts(WEDDING),
            Resolve,
            ME.picks_up_to(MEMNITE),
            // The opponent exiles nothing, and then there is nothing to time travel.
            THEM.done_picking(),
            ME.has(Zone::Exile, MEMNITE, 1),
            ME.has(Zone::Graveyard, WEDDING, 1),
            THEM.has(Zone::Hand, LIONS, 1),
            THEM.has(Zone::Hand, ISLAND, 2),
            stack(0),
        ]),
];

const SAGA: &[Scenario] = &[
    Scenario::new("The Parting of the Ways suspends the nonland cards and time travels twice")
        .interaction(&[RIFT_BOLT, MEMNITE])
        .battlefield(P0, &[MOUNTAIN; 6])
        .hand(P0, &[PARTING])
        .library(
            P0,
            &[
                RIFT_BOLT, ISLAND, MEMNITE, MOUNTAIN, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .library(P1, &[ISLAND; 4])
        .actions(&[
            ME.casts(PARTING),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Exile, 5),
            // Rift Bolt loses the first of its three counters in the upkeep. Memnite has none.
            advance_to(3, TurnStep::Draw),
            ME.passes(),
            ME.counters(PARTING, CounterKind::Lore, 2),
            Resolve,
            ME.picks_up_to(RIFT_BOLT),
            REMOVE,
            ME.picks_up_to(RIFT_BOLT),
            REMOVE,
            stack(1),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, RIFT_BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.has(Zone::Exile, MEMNITE, 1),
        ]),
    Scenario::new("The Parting of the Ways gives suspend to a creature card it exiles")
        .interaction(&[LIONS])
        .battlefield(P0, &[MOUNTAIN; 6])
        .hand(P0, &[PARTING])
        .library(P0, &[LIONS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            ME.casts(PARTING),
            Resolve,
            Resolve,
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            Resolve,
            ME.chooses(DecisionKind::CastOffer, LIONS),
            Resolve,
            ME.controls(LIONS, 1),
        ]),
    Scenario::new("The Parting of the Ways destroys one artifact of each opponent")
        .interaction(&[MIND_STONE, SOL_RING])
        .seats(3)
        .permanents(
            P0,
            &[
                Permanent::new(PARTING).counters(CounterKind::Lore, 2),
                Permanent::new(Prop::Artifact),
            ],
        )
        .battlefield(P1, &[SOL_RING, Prop::Artifact])
        .battlefield(P2, &[MIND_STONE, Prop::Artifact])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 4])
        .library(P2, &[ISLAND; 4])
        .actions(&[
            advance_to(4, TurnStep::Draw),
            ME.passes(),
            ME.target_count(2),
            ME.targets(MIND_STONE),
            ME.targets(SOL_RING),
            Resolve,
            THEM.has(Zone::Graveyard, SOL_RING, 1),
            THEM.controls(Prop::Artifact, 1),
            Player(P2).has(Zone::Graveyard, MIND_STONE, 1),
            Player(P2).controls(Prop::Artifact, 1),
            ME.controls(Prop::Artifact, 1),
            ME.has(Zone::Graveyard, PARTING, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (DOCTOR, THREE_TIMES),
    (DOCTOR, ATTACKS),
    (WEDDING, BOTH_SUSPEND),
    (PARTING, SAGA),
];
