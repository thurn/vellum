//! "Whenever this creature or a creature it's paired with is dealt damage": damage dealt to each
//! of a soulbond pair is an event of its own (see CR 603.2c), even when it is dealt at once.

use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{P0, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::names;

const DONNA: &str = names::DONNA_NOBLE;
const BEARS: &str = names::GRIZZLY_BEARS;
const SWEEP: &str = names::PYROCLASM;
const SHOCK: &str = names::SHOCK;

const LANDS: &[&str] = &[
    BEARS,
    names::MOUNTAIN,
    names::MOUNTAIN,
    names::MOUNTAIN,
    names::MOUNTAIN,
    names::MOUNTAIN,
    names::MOUNTAIN,
];

const SCENARIOS: &[Scenario] = &[
    Scenario::new("Damage dealt to both of a pair at once triggers once for each of them")
        .interaction(&[SWEEP])
        .battlefield(P0, LANDS)
        .hand(P0, &[DONNA, SWEEP])
        .actions(&[
            ME.casts(DONNA),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.casts(SWEEP),
            Resolve,
            // The two triggers read different damage, so their controller orders them.
            ME.chooses(DecisionKind::TriggerOrder, DONNA),
            stack(2),
            ME.has(Zone::Graveyard, BEARS, 1),
            Resolve,
            THEM.life(18),
            Resolve,
            THEM.life(16),
        ]),
    Scenario::new("Damage dealt to a creature that declined to pair does not trigger")
        .interaction(&[SHOCK])
        .battlefield(P0, LANDS)
        .hand(P0, &[DONNA, SHOCK])
        .actions(&[
            ME.casts(DONNA),
            Resolve,
            Resolve,
            ME.done_picking(),
            ME.casts(SHOCK),
            ME.targets(BEARS),
            Resolve,
            stack(0),
            THEM.life(20),
        ]),
    Scenario::new("Damage dealt to the partner alone is dealt on to an opponent")
        .interaction(&[SHOCK])
        .battlefield(P0, LANDS)
        .hand(P0, &[DONNA, SHOCK])
        .actions(&[
            ME.casts(DONNA),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.casts(SHOCK),
            ME.targets(BEARS),
            Resolve,
            stack(1),
            Resolve,
            THEM.life(18),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(DONNA, SCENARIOS)];
