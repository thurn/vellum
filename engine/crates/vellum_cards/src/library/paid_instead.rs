//! Spells cast for a cost of mana that a rule change lets their caster pay rather than their mana
//! cost ([`vellum_card::Governed::AlternativeCost`]): for any spell (Leyline of Mutation), and
//! once each turn for one cast from exile (Warped Space).
//!
//! [CR 118.9a](https://yawgatog.com/resources/magic-rules/#R1189a): "Only one alternative cost can
//! be applied to any one spell as it's being cast."

use vellum_card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names;

const LEYLINE: &str = names::LEYLINE_OF_MUTATION;
const ROOM: &str = names::CHARRED_FOYER_WARPED_SPACE;
const DRAGON: &str = names::SHIVAN_DRAGON;
const BEARS: &str = names::GRIZZLY_BEARS;
const BOLT: &str = names::LIGHTNING_BOLT;
const BURST: &str = names::BURST_LIGHTNING;
const BALLISTA: &str = names::WALKING_BALLISTA;
const THALIA: &str = names::THALIA_GUARDIAN_OF_THRABEN;
const MOUNTAIN: &str = names::MOUNTAIN;

/// Paying {W}{U}{B}{R}{G}, and paying {0} for a spell cast from exile.
const FIVE_COLORS: Castings = Castings::NONE.with_keyed(2);
const NOTHING: Castings = Castings::NONE.with_keyed(3);

const fn casts(card: &'static str, costs: Castings) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs,
    }
}

/// "You may pay {W}{U}{B}{R}{G} rather than pay the mana cost for spells you cast."
pub const FOR_ANY_SPELL: &[Scenario] = &[
    // Shivan Dragon costs {4}{R}{R}, and one Mountain makes red mana.
    Scenario::new("a spell is cast for one mana of each color rather than its mana cost")
        .interaction(&[DRAGON])
        .battlefield(
            P0,
            &[
                LEYLINE,
                names::PLAINS,
                names::ISLAND,
                names::SWAMP,
                MOUNTAIN,
                names::FOREST,
            ],
        )
        .hand(P0, &[DRAGON])
        .actions(&[
            casts(DRAGON, FIVE_COLORS),
            Resolve,
            ME.controls(DRAGON, 1),
            ME.tapped(names::PLAINS, 1),
            ME.tapped(names::ISLAND, 1),
            ME.tapped(names::SWAMP, 1),
            ME.tapped(MOUNTAIN, 1),
            ME.tapped(names::FOREST, 1),
        ]),
    Scenario::new("a spell may still be cast for its mana cost beside one mana of each color")
        .interaction(&[BOLT])
        .battlefield(
            P0,
            &[
                LEYLINE,
                names::PLAINS,
                names::ISLAND,
                names::SWAMP,
                MOUNTAIN,
                names::FOREST,
            ],
        )
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.tapped(MOUNTAIN, 1),
            ME.tapped(names::PLAINS, 0),
        ]),
    // "If a spell has {X} in its mana cost, you must choose 0 as the value of X": Walking Ballista
    // enters with no counters, a 0/0.
    Scenario::new("X is 0 in a spell cast for one mana of each color")
        .interaction(&[BALLISTA])
        .battlefield(
            P0,
            &[
                LEYLINE,
                names::PLAINS,
                names::ISLAND,
                names::SWAMP,
                MOUNTAIN,
                names::FOREST,
            ],
        )
        .hand(P0, &[BALLISTA])
        .actions(&[
            casts(BALLISTA, FIVE_COLORS),
            Resolve,
            ME.controls(BALLISTA, 0),
            ME.has(Zone::Graveyard, BALLISTA, 1),
        ]),
    // An additional cost and a cost increase are paid with it (see CR 601.2f): kicker {4}, and
    // Thalia's {1} for a noncreature spell.
    Scenario::new("a kicker and a cost increase are paid beside one mana of each color")
        .interaction(&[BURST, THALIA])
        .battlefield(
            P0,
            &[
                LEYLINE,
                names::PLAINS,
                names::ISLAND,
                names::SWAMP,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                names::FOREST,
            ],
        )
        .battlefield(P1, &[THALIA])
        .hand(P0, &[BURST])
        .actions(&[
            casts(BURST, Castings::only(0).with_keyed(2)),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(16),
            ME.tapped(MOUNTAIN, 6),
            ME.tapped(names::FOREST, 1),
        ]),
];

/// "Once each turn, you may pay {0} rather than pay the mana cost for a spell you cast from
/// exile." Charred Foyer, the Room's other half, exiles the cards and lets them be played.
pub const ONCE_FROM_EXILE: &[Scenario] = &[
    // Each Room exiles a card, and only one of them has Warped Space. With nothing to pay for
    // either card, P0 may pass, cast Lightning Bolt from hand or cast either card for {0}, and
    // once the Dragon is cast, pass, cast Lightning Bolt or activate the Dragon.
    Scenario::new("one spell each turn is cast from exile for {0}")
        .interaction(&[DRAGON, BOLT])
        .at(2, P1, TurnStep::End)
        .permanents(
            P0,
            &[
                Permanent::new(ROOM).doors(true, true),
                Permanent::new(ROOM).doors(true, false),
                Permanent::new(MOUNTAIN),
            ],
        )
        .hand(P0, &[BOLT])
        .library(P0, &[DRAGON, BEARS, names::ISLAND, names::ISLAND])
        .actions(&[
            ME.passes(),
            ME.chooses(DecisionKind::TriggerOrder, ROOM),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Exile, 2),
            advance_to(3, TurnStep::PrecombatMain),
            ME.plays(names::ISLAND),
            ME.deciding(DecisionKind::Priority, 4),
            casts(DRAGON, NOTHING),
            Resolve,
            ME.controls(DRAGON, 1),
            ME.tapped(MOUNTAIN, 0),
            ME.has(Zone::Exile, BEARS, 1),
            ME.deciding(DecisionKind::Priority, 3),
        ]),
    Scenario::new("each of two Rooms lets one spell be cast from exile for {0}")
        .interaction(&[DRAGON])
        .at(2, P1, TurnStep::End)
        .permanents(
            P0,
            &[
                Permanent::new(ROOM).doors(true, true),
                Permanent::new(ROOM).doors(true, true),
            ],
        )
        .library(P0, &[DRAGON, BEARS, names::ISLAND, names::ISLAND])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            casts(DRAGON, NOTHING),
            Resolve,
            casts(BEARS, NOTHING),
            Resolve,
            ME.controls(DRAGON, 1),
            ME.controls(BEARS, 1),
        ]),
];

/// This module's scenarios by the card that has the ability.
pub(super) static BY_CARD: &[(&str, &[Scenario])] =
    &[(LEYLINE, FOR_ANY_SPELL), (ROOM, ONCE_FROM_EXILE)];
