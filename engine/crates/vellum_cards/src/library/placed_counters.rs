//! "Whenever an opponent puts one or more counters on a creature they control, they put the same
//! number and kind of counters on this creature." ([`vellum_card::Trigger::is_on_putters_own`] and
//! [`vellum_card::CounterChoice::RepeatPlacedCounters`]): the player who puts the counters
//! must control the creature, and they put the second ones, too.
//!
//! The player matters to whatever replaces counters a player puts ([CR 122.6a]): "If an object
//! enters the battlefield with counters on it, the effect causing the object to be given counters
//! may specify which player puts those counters on it."
//!
//! [CR 122.6a]: https://yawgatog.com/resources/magic-rules/#R1226a

use vellum_engine::TurnStep;
use vellum_engine::state::CounterKind::PlusOne;
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, stack};

use crate::{names, props};

const PLAGIARIST: &str = names::BOLD_PLAGIARIST;
/// "Put a +1/+1 counter on target creature. It gains flying and indestructible until end of turn."
const TECHNIQUE: &str = names::LIGHTFOOT_TECHNIQUE;
const VORINCLEX: &str = names::VORINCLEX_MONSTROUS_RAIDER;
const PLAINS: &str = names::PLAINS;
const CREATURE: &str = props::VANILLA.card;
const OTHER: &str = props::GREEN_CREATURE.card;

const THIRD: Player = Player(P2);

/// Player 1's main phase, in which they can cast the spell that puts a counter.
const THEIR_TURN: Scenario = Scenario::new("their turn")
    .at(2, P1, TurnStep::PrecombatMain)
    .battlefield(P0, &[PLAGIARIST])
    .battlefield(P1, &[CREATURE, PLAINS, PLAINS])
    .hand(P1, &[TECHNIQUE])
    .interaction(&[TECHNIQUE]);

const REPEATED: &[Scenario] = &[
    THEIR_TURN
        .titled("an opponent's +1/+1 counter on their own creature is repeated")
        .actions(&[
            THEM.casts(TECHNIQUE),
            THEM.targets(CREATURE),
            Resolve,
            stack(1),
            Resolve,
            THEM.counters(CREATURE, PlusOne, 1),
            ME.counters(PLAGIARIST, PlusOne, 1),
        ]),
    THEIR_TURN
        .titled("an opponent's counter on a creature they don't control is not repeated")
        .seats(3)
        .battlefield(P2, &[OTHER])
        .actions(&[
            THEM.casts(TECHNIQUE),
            THEM.targets(OTHER),
            Resolve,
            stack(0),
            THIRD.counters(OTHER, PlusOne, 1),
            ME.counters(PLAGIARIST, PlusOne, 0),
        ]),
    THEIR_TURN
        .titled("the opponent's Vorinclex doubles the counters they repeat, as theirs")
        .battlefield(P1, &[CREATURE, VORINCLEX, PLAINS, PLAINS])
        .interaction(&[TECHNIQUE, VORINCLEX])
        .actions(&[
            THEM.casts(TECHNIQUE),
            THEM.targets(CREATURE),
            Resolve,
            THEM.counters(CREATURE, PlusOne, 2),
            Resolve,
            ME.counters(PLAGIARIST, PlusOne, 4),
        ]),
    // The opponent puts the repeated counters, and on a creature that they don't control, so
    // neither Plagiarist is about them.
    THEIR_TURN
        .titled("two players' Bold Plagiarists repeat the counter once each")
        .seats(3)
        .battlefield(P2, &[PLAGIARIST])
        .actions(&[
            THEM.casts(TECHNIQUE),
            THEM.targets(CREATURE),
            Resolve,
            stack(2),
            Resolve,
            Resolve,
            stack(0),
            ME.counters(PLAGIARIST, PlusOne, 1),
            THIRD.counters(PLAGIARIST, PlusOne, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(PLAGIARIST, REPEATED)];
