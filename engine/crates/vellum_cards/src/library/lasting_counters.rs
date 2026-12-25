//! A replacement effect of counters that a resolving ability starts for a while: Prairie Dog's
//! "Until end of turn, if you would put one or more +1/+1 counters on a creature you control, put
//! that many plus one +1/+1 counters on it instead."

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const DOG: &str = names::PRAIRIE_DOG;
const SEASON: &str = names::DOUBLING_SEASON;
/// {W} sorcery: "Put a +1/+1 counter on target creature. Draw a card."
const HONOR: &str = names::HONOR;
/// {1}{G}{W} instant: "Put a +1/+1 counter on target creature. Put a +1/+1 counter on target
/// creature."
const BOND: &str = names::COMMON_BOND;
/// Enters with three +1/+1 counters, for {5}.
const SHIMMERER: &str = names::ADAPTIVE_SHIMMERER;
const STUDENT: &str = names::STUDENT_OF_WARFARE;
const BOLT: &str = names::LIGHTNING_BOLT;
const BEAR: &str = props::VANILLA.card;
const FLIER: &str = props::FLIER.card;
const PLAINS: &str = names::PLAINS;
const PLUS_ONE: CounterKind = CounterKind::PlusOne;
/// The place of the Dog's activated ability among its abilities.
const MORE: u8 = 1;
const LAND: Permanent = Permanent::new(PLAINS);

/// Each effect applies once to each time counters are put ([CR 614.5]): "A replacement effect
/// doesn't invoke itself repeatedly; it gets only one opportunity to affect an event". It is about
/// counters that "you" put, the player who activated the ability, on a creature that player
/// controls then, one that enters with counters included ([CR 122.6]).
///
/// [CR 122.6]: https://yawgatog.com/resources/magic-rules/#R1226
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
const EACH_ONCE: &[Scenario] = &[
    Scenario::new("Prairie Dog's ability adds one to each +1/+1 counter you put this turn")
        .interaction(&[HONOR])
        .battlefield(
            P0,
            &[
                DOG, BEAR, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
            ],
        )
        .hand(P0, &[HONOR, HONOR])
        .library(P0, &[PLAINS; 3])
        .battlefield(P1, &[FLIER])
        .actions(&[
            ME.activates(DOG, MORE),
            Resolve,
            ME.casts(HONOR),
            ME.targets(BEAR),
            Resolve,
            ME.counters(BEAR, PLUS_ONE, 2),
            // The opponent's creature is given no more than the card says.
            ME.casts(HONOR),
            ME.targets(FLIER),
            Resolve,
            THEM.counters(FLIER, PLUS_ONE, 1),
        ]),
    Scenario::new("Prairie Dog's ability activated twice adds two")
        .interaction(&[HONOR])
        .permanents(
            P0,
            &[
                Permanent::new(DOG),
                Permanent::new(BEAR),
                LAND,
                LAND,
                LAND,
                LAND,
                LAND,
                LAND,
                LAND,
                LAND,
                LAND,
                LAND,
                LAND,
            ],
        )
        .hand(P0, &[HONOR])
        .library(P0, &[PLAINS; 3])
        .actions(&[
            ME.activates(DOG, MORE),
            Resolve,
            ME.activates(DOG, MORE),
            Resolve,
            ME.casts(HONOR),
            ME.targets(BEAR),
            Resolve,
            ME.counters(BEAR, PLUS_ONE, 3),
        ]),
    Scenario::new("Prairie Dog's ability adds one to the counters your creature enters with")
        .interaction(&[SHIMMERER])
        .permanents(
            P0,
            &[
                Permanent::new(DOG),
                LAND,
                LAND,
                LAND,
                LAND,
                LAND,
                LAND,
                LAND,
                LAND,
                LAND,
                LAND,
            ],
        )
        .hand(P0, &[SHIMMERER])
        .actions(&[
            ME.activates(DOG, MORE),
            Resolve,
            ME.casts(SHIMMERER),
            Resolve,
            ME.counters(SHIMMERER, PLUS_ONE, 4),
        ]),
    Scenario::new("Prairie Dog's ability leaves alone the counters an opponent puts")
        .interaction(&[BOND])
        .battlefield(P0, &[DOG, BEAR, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[FLIER, names::FOREST, names::FOREST, PLAINS])
        .hand(P1, &[BOND])
        .actions(&[
            ME.activates(DOG, MORE),
            Resolve,
            ME.passes(),
            THEM.casts(BOND),
            THEM.targets(BEAR),
            THEM.targets(FLIER),
            ME.counters(BEAR, PLUS_ONE, 1),
            THEM.counters(FLIER, PLUS_ONE, 1),
        ]),
    Scenario::new("Prairie Dog's ability leaves alone counters of another kind")
        .interaction(&[STUDENT])
        .battlefield(
            P0,
            &[DOG, STUDENT, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS],
        )
        .actions(&[
            ME.activates(DOG, MORE),
            Resolve,
            ME.activates(STUDENT, 0),
            Resolve,
            ME.counters(STUDENT, CounterKind::Level, 1),
        ]),
    Scenario::new("Prairie Dog's ability adds one to its own end step counter")
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[DOG, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .actions(&[
            ME.activates(DOG, MORE),
            Resolve,
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.counters(DOG, PLUS_ONE, 2),
        ]),
];

/// The effect lasts as long as it says ([CR 611.2a]): "A continuous effect generated by the
/// resolution of a spell or ability lasts as long as stated by the spell or ability creating
/// it". So it outlives the creature whose ability made it, and ends with the turn.
///
/// [CR 611.2a]: https://yawgatog.com/resources/magic-rules/#R6112a
const UNTIL_END_OF_TURN: &[Scenario] = &[
    Scenario::new("Prairie Dog's effect outlives Prairie Dog")
        .interaction(&[HONOR, BOLT])
        .battlefield(
            P0,
            &[DOG, BEAR, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS],
        )
        .hand(P0, &[HONOR])
        .library(P0, &[PLAINS; 3])
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.activates(DOG, MORE),
            Resolve,
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(DOG),
            ME.has(Zone::Graveyard, DOG, 1),
            ME.casts(HONOR),
            Resolve,
            ME.counters(BEAR, PLUS_ONE, 2),
        ]),
    Scenario::new("Prairie Dog's effect ends with the turn")
        .interaction(&[HONOR])
        .permanents(
            P0,
            &[
                Permanent::new(DOG).sick(),
                Permanent::new(BEAR).sick(),
                LAND,
                LAND,
                LAND,
                LAND,
                LAND,
            ],
        )
        .hand(P0, &[HONOR])
        .library(P0, &[PLAINS; 4])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.activates(DOG, MORE),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(HONOR),
            ME.targets(BEAR),
            Resolve,
            ME.counters(BEAR, PLUS_ONE, 1),
        ]),
];

/// With an effect that doubles the counters, their creature's controller chooses which applies
/// first ([CR 616.1]): "the affected object's controller (or its owner if it has no controller) or
/// the affected player chooses one to apply". Prairie Dog stands for its effect in the choice.
///
/// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
const ORDERED: &[Scenario] = &[
    Scenario::new("Prairie Dog adds one counter before Doubling Season doubles them")
        .interaction(&[HONOR, SEASON])
        .battlefield(
            P0,
            &[
                DOG, SEASON, BEAR, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
            ],
        )
        .hand(P0, &[HONOR])
        .library(P0, &[PLAINS; 3])
        .actions(&[
            ME.activates(DOG, MORE),
            Resolve,
            ME.casts(HONOR),
            ME.targets(BEAR),
            Resolve,
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.picks(DOG),
            ME.counters(BEAR, PLUS_ONE, 4),
        ]),
    Scenario::new("Prairie Dog adds one counter after Doubling Season doubles them")
        .interaction(&[HONOR, SEASON])
        .battlefield(
            P0,
            &[
                DOG, SEASON, BEAR, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
            ],
        )
        .hand(P0, &[HONOR])
        .library(P0, &[PLAINS; 3])
        .actions(&[
            ME.activates(DOG, MORE),
            Resolve,
            ME.casts(HONOR),
            ME.targets(BEAR),
            Resolve,
            ME.picks(SEASON),
            ME.counters(BEAR, PLUS_ONE, 3),
        ]),
];

/// "If you haven't cast a spell from your hand this turn", asked again as the ability resolves
/// ([CR 603.4]): "it checks the stated condition again as it resolves".
///
/// [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
const FROM_HAND: &[Scenario] = &[
    Scenario::new("Prairie Dog grows at the end of a turn with no spell cast from hand")
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[DOG])
        .actions(&[
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.pt(DOG, 3, 3),
        ]),
    Scenario::new("A spell cast from hand with Prairie Dog's ability on the stack stops it")
        .interaction(&[BOLT])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[DOG, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            advance_to(1, TurnStep::End),
            stack(1),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            ME.counters(DOG, PLUS_ONE, 0),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (DOG, EACH_ONCE),
    (DOG, UNTIL_END_OF_TURN),
    (DOG, ORDERED),
    (DOG, FROM_HAND),
];
