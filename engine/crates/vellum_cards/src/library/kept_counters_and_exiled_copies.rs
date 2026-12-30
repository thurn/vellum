//! Counters that stay on a card as it changes zones
//! ([`vellum_card::Ability::retain_counters_except`], an exception to [CR 122.2]), and a permanent
//! that enters as a copy of a card in exile ([`vellum_card::Replacement::copy_from_exile`],
//! [CR 707.5]).
//!
//! [CR 122.2]: https://yawgatog.com/resources/magic-rules/#R1222
//! [CR 707.5]: https://yawgatog.com/resources/magic-rules/#R7075

use vellum_card::{Castings, CounterKind, FaceIx, Subtype, Zone};
use vellum_engine::TurnStep;
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;

const IMMORTAL: &str = names::ME_THE_IMMORTAL;
const MASTER: &str = names::THE_MASTER_FORMED_ANEW;
const FLOOD: &str = names::THE_FLOOD_OF_MARS;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const CLONE: &str = names::CLONE;
const MURDER: &str = names::MURDER;
const SWORDS: &str = names::SWORDS_TO_PLOWSHARES;
const UNSUMMON: &str = names::UNSUMMON;
const JAILER: &str = names::YIXLID_JAILER;
const HUMILITY: &str = names::HUMILITY;
const SEASON: &str = names::DOUBLING_SEASON;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;
const PLAINS: &str = names::PLAINS;

const PLUS_ONE: CounterKind = CounterKind::PlusOne;
const LAND: Permanent = Permanent::new(FOREST);
const BLUE: Permanent = Permanent::new(ISLAND);
const RED: Permanent = Permanent::new(MOUNTAIN);
const WHITE: Permanent = Permanent::new(PLAINS);
const BLACK: Permanent = Permanent::new(SWAMP);

/// Me, the Immortal with a counter: 4/4.
const COUNTED: Permanent = Permanent::new(IMMORTAL).counters(PLUS_ONE, 1);

/// Casts it from the graveyard, which then asks for the two cards to discard.
const FROM_GRAVEYARD: Action = Action::Cast {
    player: P0,
    card: IMMORTAL,
    face: FaceIx::FRONT,
    costs: Castings::only(0),
};

/// Me, the Immortal's counters go with it to every zone but a hand and a library, whatever put them
/// there, and count in each zone it is in ([CR 122.1a]).
///
/// [CR 122.1a]: https://yawgatog.com/resources/magic-rules/#R1221a
// A land in hand keeps each main phase open: the trigger at the beginning of combat asks something.
const KEPT: &[Scenario] = &[
    Scenario::new("Counters stay on Me, the Immortal through the graveyard and the stack")
        .interaction(&[MURDER])
        .permanents(
            P0,
            &[COUNTED, LAND, LAND, LAND, BLUE, RED, BLACK, BLACK, BLACK],
        )
        .hand(P0, &[MURDER, BEARS, GIANT, SWAMP])
        .actions(&[
            ME.casts(MURDER),
            Resolve,
            FROM_GRAVEYARD,
            ME.picks(BEARS),
            ME.picks(GIANT),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Graveyard, GIANT, 1),
            Resolve,
            ME.pt(IMMORTAL, 4, 4),
            ME.counters(IMMORTAL, PLUS_ONE, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            Resolve,
            ME.chooses_counter(PLUS_ONE),
            ME.counters(IMMORTAL, PLUS_ONE, 2),
        ]),
    Scenario::new("Counters stay on Me, the Immortal in exile")
        .interaction(&[SWORDS])
        .permanents(P0, &[COUNTED])
        .permanents(P1, &[Permanent::new(PLAINS)])
        .hand(P1, &[SWORDS])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.casts(SWORDS),
            Resolve,
            ME.pt_in(Zone::Exile, IMMORTAL, 4, 4),
        ]),
    Scenario::new("Me, the Immortal loses its counters in its owner's hand")
        .interaction(&[UNSUMMON])
        .permanents(P0, &[COUNTED, LAND, LAND, LAND, BLUE, BLUE, RED])
        .hand(P0, &[UNSUMMON])
        .actions(&[
            ME.casts(UNSUMMON),
            Resolve,
            ME.pt_in(Zone::Hand, IMMORTAL, 3, 3),
            ME.casts(IMMORTAL),
            Resolve,
            ME.pt(IMMORTAL, 3, 3),
            advance_to(1, TurnStep::BeginningOfCombat),
            Resolve,
            ME.chooses_counter(PLUS_ONE),
            ME.counters(IMMORTAL, PLUS_ONE, 1),
        ]),
    Scenario::new("Doubling Season does not double counters that stay on Me, the Immortal")
        .interaction(&[SEASON, MURDER])
        .permanents(
            P0,
            &[
                COUNTED,
                Permanent::new(SEASON),
                LAND,
                LAND,
                LAND,
                BLUE,
                RED,
                BLACK,
                BLACK,
                BLACK,
            ],
        )
        .hand(P0, &[MURDER, BEARS, GIANT, SWAMP])
        .actions(&[
            ME.casts(MURDER),
            Resolve,
            FROM_GRAVEYARD,
            ME.picks(BEARS),
            ME.picks(GIANT),
            Resolve,
            ME.counters(IMMORTAL, PLUS_ONE, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            Resolve,
            ME.chooses_counter(PLUS_ONE),
            ME.counters(IMMORTAL, PLUS_ONE, 3),
        ]),
    Scenario::new("Me, the Immortal keeps no counters if it dies without its abilities")
        .interaction(&[HUMILITY, MURDER])
        .permanents(
            P0,
            &[COUNTED, Permanent::new(HUMILITY), BLACK, BLACK, BLACK],
        )
        .hand(P0, &[MURDER])
        .actions(&[
            ME.casts(MURDER),
            Resolve,
            ME.pt_in(Zone::Graveyard, IMMORTAL, 3, 3),
        ]),
    Scenario::new(
        "Me, the Immortal loses its counters as it leaves a graveyard under Yixlid Jailer",
    )
    .interaction(&[JAILER, MURDER, names::ZOMBIFY])
    .permanents(
        P0,
        &[
            COUNTED,
            Permanent::new(JAILER),
            BLACK,
            BLACK,
            BLACK,
            BLACK,
            BLACK,
            BLACK,
            BLACK,
        ],
    )
    .hand(P0, &[MURDER, names::ZOMBIFY, SWAMP])
    .actions(&[
        ME.casts(MURDER),
        ME.targets(IMMORTAL),
        Resolve,
        ME.casts(names::ZOMBIFY),
        Resolve,
        ME.pt(IMMORTAL, 3, 3),
        advance_to(1, TurnStep::BeginningOfCombat),
        Resolve,
        ME.chooses_counter(PLUS_ONE),
        ME.counters(IMMORTAL, PLUS_ONE, 1),
    ]),
    Scenario::new("A copy of Me, the Immortal keeps its counters only as it dies")
        .interaction(&[CLONE, names::WRATH_OF_GOD, names::ZOMBIFY])
        .permanents(P1, &[Permanent::new(IMMORTAL)])
        .permanents(
            P0,
            &[
                BLUE, BLUE, BLUE, BLUE, WHITE, WHITE, WHITE, WHITE, BLACK, BLACK, BLACK, BLACK,
            ],
        )
        .hand(P0, &[CLONE, names::WRATH_OF_GOD, names::ZOMBIFY])
        .actions(&[
            ME.casts(CLONE),
            Resolve,
            ME.picks_up_to(IMMORTAL),
            advance_to(1, TurnStep::BeginningOfCombat),
            Resolve,
            ME.chooses_counter(PLUS_ONE),
            ME.counters(IMMORTAL, PLUS_ONE, 1),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(names::WRATH_OF_GOD),
            Resolve,
            ME.pt_in(Zone::Graveyard, CLONE, 1, 1),
            ME.casts(names::ZOMBIFY),
            Resolve,
            // With no creature to copy it is 0/0, and the counter that would save it is gone.
            ME.has(Zone::Graveyard, CLONE, 1),
        ]),
];

/// The Master, Formed Anew exiles a creature as it is cast and enters as a copy of a creature card
/// in exile with a takeover counter on it, without the counter.
const FROM_EXILE: &[Scenario] = &[
    Scenario::new("The Master enters as a copy of the creature it exiled")
        .interaction(&[GIANT])
        .permanents(
            P0,
            &[Permanent::new(GIANT).counters(PLUS_ONE, 1), BLUE, BLACK],
        )
        .exile(P0, &[BEARS])
        .hand(P0, &[MASTER])
        .actions(&[
            ME.casts(MASTER),
            stack(2),
            Resolve,
            ME.yes(),
            ME.has(Zone::Exile, GIANT, 1),
            Resolve,
            ME.picks_up_to(GIANT),
            ME.controls(GIANT, 1),
            ME.pt(GIANT, 3, 3),
            ME.counters(GIANT, CounterKind::Takeover, 0),
        ]),
    Scenario::new("The Master may copy nothing")
        .interaction(&[GIANT])
        .permanents(P0, &[Permanent::new(GIANT), BLUE, BLACK])
        .hand(P0, &[MASTER])
        .actions(&[
            ME.casts(MASTER),
            Resolve,
            ME.yes(),
            Resolve,
            ME.done_picking(),
            ME.pt(MASTER, 0, 1),
        ]),
    Scenario::new("A second Master may copy an opponent's card that the first one exiled")
        .interaction(&[GIANT, names::ACT_OF_TREASON])
        .permanents(
            P0,
            &[BLUE, BLUE, BLUE, BLUE, BLACK, BLACK, BLACK, BLACK, RED],
        )
        .permanents(P1, &[Permanent::new(GIANT)])
        .hand(P0, &[MASTER, MASTER, names::ACT_OF_TREASON])
        .actions(&[
            ME.casts(names::ACT_OF_TREASON),
            Resolve,
            ME.casts(MASTER),
            Resolve,
            ME.yes(),
            THEM.has(Zone::Exile, GIANT, 1),
            Resolve,
            ME.picks_up_to(GIANT),
            ME.controls(GIANT, 1),
            ME.casts(MASTER),
            Resolve,
            ME.no(),
            Resolve,
            ME.picks_up_to(GIANT),
            ME.controls(GIANT, 2),
        ]),
];

const fn attacks(name: &'static str) -> Scenario {
    Scenario::new(name).battlefield(P0, &[FLOOD])
}

/// The Flood of Mars makes a creature a copy of it and a land an Island as well, for good.
const FLOODED: &[Scenario] = &[
    attacks("The Flood of Mars makes a creature a copy of it")
        .permanents(P1, &[Permanent::new(BEARS)])
        .actions(&[
            ME.attacks_with(FLOOD),
            Resolve,
            THEM.controls(FLOOD, 1),
            THEM.counters(FLOOD, CounterKind::Flood, 1),
            THEM.pt(FLOOD, 3, 3),
        ]),
    attacks("The Flood of Mars is copied as it last was once it has left")
        .at(1, P0, TurnStep::BeginningOfCombat)
        .interaction(&[UNSUMMON])
        .permanents(P1, &[Permanent::new(BEARS), BLUE, BLUE])
        .hand(P1, &[UNSUMMON, UNSUMMON])
        .actions(&[
            THEM.passes(),
            ME.attacks_with(FLOOD),
            ME.targets(BEARS),
            THEM.casts(UNSUMMON),
            THEM.targets(FLOOD),
            Resolve,
            ME.has(Zone::Hand, FLOOD, 1),
            Resolve,
            THEM.controls(FLOOD, 1),
            THEM.pt(FLOOD, 3, 3),
        ]),
    attacks("The Flood of Mars makes a land an Island in addition to its other types")
        .permanents(P1, &[Permanent::new(FOREST)])
        .actions(&[
            ME.attacks_with(FLOOD),
            Resolve,
            THEM.counters(FOREST, CounterKind::Flood, 1),
            THEM.has_subtype(FOREST, Subtype::Island, true),
            THEM.has_subtype(FOREST, Subtype::Forest, true),
        ]),
    attacks("A land that is a creature becomes a copy of The Flood of Mars and no Island")
        .at(1, P0, TurnStep::BeginningOfCombat)
        .interaction(&[names::MUTAVAULT])
        .permanents(P1, &[Permanent::new(names::MUTAVAULT), BLUE])
        .actions(&[
            THEM.passes(),
            ME.attacks_with(FLOOD),
            ME.targets(names::MUTAVAULT),
            THEM.activates(names::MUTAVAULT, 1),
            Resolve,
            Resolve,
            THEM.controls(FLOOD, 1),
            THEM.counters(FLOOD, CounterKind::Flood, 1),
            THEM.has_subtype(FLOOD, Subtype::Island, false),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(IMMORTAL, KEPT), (MASTER, FROM_EXILE), (FLOOD, FLOODED)];
