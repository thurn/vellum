//! Triggers on bending ([`vellum_engine::card::Acts::BENDS`]) and what Avatar Aang and Aang,
//! Master of Elements do: "Whenever you waterbend, earthbend, firebend, or airbend, draw a
//! card.", "Spells you cast cost {W}{U}{B}{R}{G} less to cast." and the choice to transform at
//! each upkeep.

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const AANG: &str = names::AVATAR_AANG;
const MASTER: &str = names::AANG_MASTER_OF_ELEMENTS;
/// "Waterbend {3}: This creature can't be blocked this turn."
const KOI: &str = names::GIANT_KOI;
/// "Earthbend 4.", for {3}{G}.
const LESSON: &str = names::EARTHBENDING_LESSON;
/// "Airbend target nonland permanent. Draw a card.", for {2}{W}.
const AIR_LESSON: &str = names::AIRBENDING_LESSON;
/// A 2/2 with firebending 1.
const SAGES: &str = names::FIRE_SAGES;
/// A 3/5 for {4}{W} with no abilities.
const MASTODON: &str = names::SIEGE_MASTODON;
/// A 4/4 with flying and vigilance for {3}{W}{W}.
const ANGEL: &str = names::SERRA_ANGEL;
/// An 8/8 for {W}{U}{B}{R}{G} with no abilities.
const FUSION: &str = names::FUSION_ELEMENTAL;
/// "Search your library for a card, put that card into your hand, then shuffle.", for {1}{B}.
const TUTOR: &str = names::DEMONIC_TUTOR;

/// An act of bending triggers as it is done ([CR 701.66b], [CR 702.189b], [CR 701.67c]): "An
/// ability that triggers whenever a player waterbends triggers whenever that player pays a
/// waterbend cost, regardless of how they paid that cost." So it is above the ability whose
/// waterbend cost was paid, and waits for an earthbend and a firebending ability to resolve.
///
/// [CR 701.66b]: https://yawgatog.com/resources/magic-rules/#R70166b
/// [CR 701.67c]: https://yawgatog.com/resources/magic-rules/#R70167c
/// [CR 702.189b]: https://yawgatog.com/resources/magic-rules/#R702189b
pub const BENDS: &[Scenario] = &[
    Scenario::new("Waterbending, earthbending and firebending each draw Avatar Aang a card")
        .interaction(&[KOI, LESSON])
        .battlefield(
            P0,
            &[
                AANG,
                KOI,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .hand(P0, &[LESSON])
        .library(P0, &[names::PLAINS; 5])
        .actions(&[
            ME.activates(KOI, 0),
            // Mana pays all of the waterbend cost.
            ME.answers(DecisionKind::ManaPayment, Pick::Done),
            ME.tapped(AANG, 0),
            ME.tapped(KOI, 0),
            ME.tapped(names::FOREST, 3),
            stack(2),
            Resolve,
            ME.has(Zone::Hand, names::PLAINS, 1),
            Resolve,
            ME.casts(LESSON),
            ME.targets(names::FOREST),
            stack(1),
            Resolve,
            stack(1),
            Resolve,
            ME.has(Zone::Hand, names::PLAINS, 2),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(AANG),
            ME.done_attacking(),
            stack(1),
            Resolve,
            stack(1),
            Resolve,
            ME.has(Zone::Hand, names::PLAINS, 3),
            // Only three of the four ways: Aang stays as he is.
            ME.controls(AANG, 1),
            ME.pt(AANG, 4, 4),
        ]),
    Scenario::new("The fourth way of bending in a turn transforms Avatar Aang")
        .interaction(&[KOI, AIR_LESSON, LESSON, SAGES])
        .battlefield(
            P0,
            &[
                AANG,
                KOI,
                SAGES,
                props::VANILLA.card,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .hand(P0, &[AIR_LESSON, LESSON])
        .library(P0, &[names::ISLAND; 6])
        .actions(&[
            ME.activates(KOI, 0),
            ME.chooses(DecisionKind::ManaPayment, AANG),
            ME.chooses(DecisionKind::ManaPayment, KOI),
            ME.chooses(DecisionKind::ManaPayment, props::VANILLA.card),
            Resolve,
            ME.has(Zone::Hand, names::ISLAND, 1),
            Resolve,
            ME.casts(AIR_LESSON),
            ME.targets(props::VANILLA.card),
            Resolve,
            // The Lesson draws a card itself, and so does Aang's trigger above it.
            stack(1),
            Resolve,
            ME.has(Zone::Hand, names::ISLAND, 3),
            ME.casts(LESSON),
            ME.targets(names::FOREST),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, names::ISLAND, 4),
            ME.controls(AANG, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            // The only creature that can attack, since the others are tapped or gone.
            ME.attacks_with(SAGES),
            Resolve,
            stack(1),
            Resolve,
            ME.has(Zone::Hand, names::ISLAND, 5),
            ME.controls(MASTER, 1),
        ]),
    Scenario::new("A waterbend cost paid by tapping creatures draws Avatar Aang a card")
        .interaction(&[KOI])
        .battlefield(P0, &[AANG, KOI, props::VANILLA.card])
        .library(P0, &[names::PLAINS; 2])
        .actions(&[
            ME.activates(KOI, 0),
            ME.chooses(DecisionKind::ManaPayment, AANG),
            ME.chooses(DecisionKind::ManaPayment, KOI),
            // The third is the only way left to pay, so it taps unasked.
            ME.tapped(props::VANILLA.card, 1),
            stack(2),
            Resolve,
            ME.has(Zone::Hand, names::PLAINS, 1),
        ]),
    Scenario::new("An opponent's earthbend doesn't draw Avatar Aang a card")
        .interaction(&[LESSON])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[AANG])
        .library(P0, &[names::PLAINS; 2])
        .battlefield(P1, &[names::FOREST; 4])
        .hand(P1, &[LESSON])
        .actions(&[
            THEM.casts(LESSON),
            Resolve,
            stack(0),
            ME.has_cards(Zone::Hand, 0),
        ]),
];

/// A reduction by colored mana ([CR 118.7c]): "If a cost is reduced by an amount of colored mana
/// that exceeds its mana component of that color, the cost's mana component of that color is
/// reduced to nothing and the cost's generic mana component is reduced by the difference." What
/// is left of a color must still be paid with it, and generic mana can't go below none.
///
/// [CR 118.7c]: https://yawgatog.com/resources/magic-rules/#R1187c
pub const COST: &[Scenario] = &[
    Scenario::new("Aang, Master of Elements makes {4}{W} and {W}{U}{B}{R}{G} cost nothing")
        .interaction(&[MASTODON, FUSION, TUTOR])
        .permanents(P0, &[Permanent::new(AANG).transformed()])
        .hand(P0, &[MASTODON, FUSION, TUTOR])
        .library(P0, &[names::PLAINS, names::ISLAND])
        .actions(&[
            ME.casts(MASTODON),
            Resolve,
            ME.controls(MASTODON, 1),
            ME.casts(FUSION),
            Resolve,
            ME.controls(FUSION, 1),
            // Not only creature spells: {1}{B} costs nothing too.
            ME.casts(TUTOR),
            Resolve,
            ME.chooses(DecisionKind::ChooseObject, names::PLAINS),
            ME.has(Zone::Hand, names::PLAINS, 1),
        ]),
    Scenario::new("Aang, Master of Elements leaves one white mana of {3}{W}{W} to pay")
        .interaction(&[ANGEL])
        .permanents(
            P0,
            &[
                Permanent::new(AANG).transformed(),
                Permanent::new(names::ISLAND),
                Permanent::new(names::PLAINS),
            ],
        )
        .hand(P0, &[ANGEL])
        .actions(&[
            ME.casts(ANGEL),
            ME.tapped(names::PLAINS, 1),
            ME.tapped(names::ISLAND, 0),
            Resolve,
            ME.controls(ANGEL, 1),
        ]),
    Scenario::new("Aang, Master of Elements doesn't reduce an opponent's spells")
        .interaction(&[MASTODON])
        .at(2, P1, TurnStep::PrecombatMain)
        .permanents(P0, &[Permanent::new(AANG).transformed()])
        .battlefield(P1, &[names::PLAINS; 5])
        // The land in hand to play keeps the turn at the main phase once the spell resolves.
        .hand(P1, &[MASTODON, names::PLAINS])
        .actions(&[
            THEM.casts(MASTODON),
            THEM.tapped(names::PLAINS, 5),
            Resolve,
            THEM.controls(MASTODON, 1),
        ]),
];

/// "At the beginning of each upkeep, you may transform Aang, Master of Elements. If you do,
/// ...": asked at an opponent's upkeep too, and a no does none of the rest.
pub const UPKEEP: &[Scenario] = &[
    Scenario::new("Aang, Master of Elements transforms at an opponent's upkeep and does the rest")
        .at(1, P0, TurnStep::End)
        .permanents(P0, &[Permanent::new(AANG).transformed()])
        .library(P0, &[names::PLAINS; 5])
        .library(P1, &[names::ISLAND; 2])
        .actions(&[
            advance_to(2, TurnStep::Upkeep),
            stack(1),
            Resolve,
            ME.yes(),
            ME.life(24),
            THEM.life(16),
            ME.has(Zone::Hand, names::PLAINS, 4),
            ME.counters(AANG, CounterKind::PlusOne, 4),
            ME.pt(AANG, 8, 8),
        ]),
    Scenario::new("Aang, Master of Elements stays transformed when his controller says no")
        .at(2, P1, TurnStep::End)
        .permanents(P0, &[Permanent::new(AANG).transformed()])
        .library(P0, &[names::PLAINS; 5])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            stack(1),
            Resolve,
            ME.no(),
            ME.life(20),
            THEM.life(20),
            // The card of the draw step that follows.
            ME.has_cards(Zone::Hand, 1),
            ME.controls(MASTER, 1),
            ME.pt(MASTER, 6, 6),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(AANG, BENDS), (AANG, COST), (AANG, UPKEEP)];
