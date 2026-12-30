//! "As an additional cost to cast this spell, you may remove any number of +1/+1 counters from among
//! creatures you control. This spell costs {2} less to cast for each counter removed this way.",
//! with Hierophant Bio-Titan. The number is announced before the total cost is determined
//! (see CR 601.2f) and the counters are removed as it is paid (see CR 601.2h).

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Pick, Resolve, THEM};

use crate::names;

/// {10}{G}{G} 12/12.
const TITAN: &str = names::HIEROPHANT_BIO_TITAN;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const FOREST: &str = names::FOREST;
const PLUS: CounterKind = CounterKind::PlusOne;

const fn forests<const N: usize>(others: [Permanent; 2]) -> [Permanent; N] {
    let mut all = [Permanent::new(FOREST); N];
    all[0] = others[0];
    all[1] = others[1];
    all
}

static SIX_FORESTS: [Permanent; 8] = forests([
    Permanent::new(BEARS).counters(PLUS, 3),
    Permanent::new(GIANT).counters(PLUS, 2),
]);

static THREE_FORESTS: [Permanent; 5] = forests([
    Permanent::new(BEARS).counters(PLUS, 5),
    Permanent::new(GIANT).counters(PLUS, 2),
]);

pub const REMOVED: &[Scenario] = &[
    Scenario::new("Four counters from two creatures take {8} off the spell")
        .permanents(P0, &SIX_FORESTS)
        .hand(P0, &[TITAN])
        .actions(&[
            ME.casts(TITAN),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 4 }),
            ME.picks(BEARS),
            ME.picks(BEARS),
            ME.picks(GIANT),
            ME.picks(GIANT),
            // {2}{G}{G}.
            ME.tapped(FOREST, 4),
            ME.counters(BEARS, PLUS, 1),
            ME.counters(GIANT, PLUS, 0),
            Resolve,
            ME.pt(TITAN, 12, 12),
        ]),
    Scenario::new("Counters past the generic mana are removed and save nothing")
        .permanents(P0, &THREE_FORESTS)
        .permanents(P1, &[Permanent::new(BEARS).counters(PLUS, 1)])
        .hand(P0, &[TITAN])
        .actions(&[
            ME.casts(TITAN),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 6 }),
            ME.picks(GIANT),
            ME.picks(BEARS),
            ME.picks(BEARS),
            ME.picks(BEARS),
            ME.picks(BEARS),
            ME.picks(BEARS),
            // {G}{G}.
            ME.tapped(FOREST, 2),
            ME.counters(BEARS, PLUS, 0),
            ME.counters(GIANT, PLUS, 1),
            THEM.counters(BEARS, PLUS, 1),
            Resolve,
            ME.has(Zone::Battlefield, TITAN, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(TITAN, REMOVED)];
