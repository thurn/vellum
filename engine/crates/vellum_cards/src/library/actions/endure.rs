//! Endure ([CR 701.63](https://yawgatog.com/resources/magic-rules/#R70163)).

use vellum_engine::Zone;
use vellum_engine::state::CounterKind;
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::{names, props};

const KIN_GUARD: &str = names::FORTRESS_KIN_GUARD;
const WARDEN: &str = names::WARDEN_OF_THE_GROVE;
const SPIRIT: &str = "Spirit Token";

const ENTERS: Scenario = Scenario::setup()
    .hand(P0, &[KIN_GUARD])
    .battlefield(P0, &[names::PLAINS; 2]);

/// The controller of the permanent chooses as the ability resolves
/// ([CR 701.63a](https://yawgatog.com/resources/magic-rules/#R70163a)): "that permanent’s
/// controller creates an N/N white Spirit creature token unless they put N +1/+1 counters on
/// that permanent."
pub const SCENARIOS: &[Scenario] = &[
    ENTERS
        .titled("A creature that endures 1 gets a +1/+1 counter and no Spirit")
        .actions(&[
            ME.casts(KIN_GUARD),
            Resolve,
            Resolve,
            ME.yes(),
            ME.pt(KIN_GUARD, 2, 3),
            ME.counters(KIN_GUARD, CounterKind::PlusOne, 1),
            ME.controls(SPIRIT, 0),
        ]),
    ENTERS
        .titled("A creature that endures 1 makes a 1/1 Spirit instead of getting a counter")
        .actions(&[
            ME.casts(KIN_GUARD),
            Resolve,
            Resolve,
            ME.no(),
            ME.controls(SPIRIT, 1),
            ME.token_pt(SPIRIT, 1, 1),
            ME.pt(KIN_GUARD, 1, 2),
        ]),
    ENTERS
        .titled("A creature that left before it endures makes the Spirit without asking")
        .hand(P1, &[props::REMOVAL.card])
        .battlefield(P1, &[names::ISLAND; 3])
        .actions(&[
            ME.casts(KIN_GUARD),
            Resolve,
            stack(1),
            ME.passes(),
            THEM.casts(props::REMOVAL.card),
            Resolve,
            ME.has(Zone::Hand, KIN_GUARD, 1),
            ME.controls(SPIRIT, 1),
            ME.token_pt(SPIRIT, 1, 1),
            stack(0),
        ]),
];

/// Warden of the Grove makes another creature endure X, the number of counters on the Warden,
/// which enters with none
/// ([CR 701.63b](https://yawgatog.com/resources/magic-rules/#R70163b)): "If a permanent is
/// instructed to endure 0, nothing happens. No counters are put on that permanent and no tokens
/// are created."
pub const ANOTHER_CREATURE: &[Scenario] = &[
    Scenario::new("A creature that endures 0 gets no counter and makes no Spirit")
        .battlefield(P0, &[WARDEN, names::ISLAND, names::ISLAND])
        .hand(P0, &[props::VANILLA.card])
        .actions(&[
            ME.casts(props::VANILLA.card),
            Resolve,
            stack(1),
            Resolve,
            ME.controls(SPIRIT, 0),
            ME.counters(props::VANILLA.card, CounterKind::PlusOne, 0),
            stack(0),
        ]),
    Scenario::new("The creature that entered endures, not the Warden that says so")
        .permanents(
            P0,
            &[Permanent::new(WARDEN).counters(CounterKind::PlusOne, 2)],
        )
        .battlefield(P0, &[names::ISLAND; 2])
        .hand(P0, &[props::VANILLA.card])
        .actions(&[
            ME.casts(props::VANILLA.card),
            Resolve,
            Resolve,
            ME.yes(),
            ME.counters(props::VANILLA.card, CounterKind::PlusOne, 2),
            ME.controls(SPIRIT, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(KIN_GUARD, SCENARIOS), (WARDEN, ANOTHER_CREATURE)];
