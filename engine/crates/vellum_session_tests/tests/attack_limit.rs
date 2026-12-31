//! What a view says of a creature that a limit on the direction of attacks keeps from some
//! opponents.

use vellum_cards::CARDS;
use vellum_cards::names::{GRIZZLY_BEARS, MYSTIC_BARRIER, PLAINS};
use vellum_engine::{Decision, GameTable, Layout, Observation, Seat, State, TurnStep};
use vellum_scenario::prelude::{ME, Resolve, THEM, stack};
use vellum_scenario::{Action, DecisionVisitor, P0, P1, P2, Scenario};
use vellum_session::StopsSetting;
use vellum_session::protocol::{
    AttackLimitView, Moment, ObjectId, PlayerView, ZoneName, player_view,
};

/// The first player's view at the last decision of a scenario.
struct Last(Option<PlayerView>);

impl DecisionVisitor for Last {
    fn decision<L: Layout>(&mut self, t: &GameTable, s: &State<L>, _: &Decision<L>) {
        let moment = Moment::Thinking {
            resolving: None,
            decision: None,
        };
        let obs = Observation::new(s, Seat::P0);
        self.0 = Some(player_view(t, obs, moment, StopsSetting::SMART, &[]));
    }
}

/// What the last view of `scenario` says of the limit on the Grizzly Bears, and the Mystic
/// Barriers on the battlefield.
fn last_limit(scenario: &Scenario) -> (Option<AttackLimitView>, Vec<ObjectId>) {
    let mut last = Last(None);
    vellum_scenario::visit_with_layout(&CARDS, scenario, &mut last)
        .unwrap_or_else(|e| panic!("{e}"));
    let view = last.0.expect("a decision");
    let on_battlefield = |name: &str| {
        let mut slots: Vec<ObjectId> = (view.objects.iter())
            .filter(|o| o.zone == ZoneName::Battlefield && o.name.as_deref() == Some(name))
            .map(|o| o.slot)
            .collect();
        slots.sort_unstable();
        slots
    };
    let bears = on_battlefield(GRIZZLY_BEARS)[0];
    let limit = view.objects.iter().find(|o| o.slot == bears);
    (
        limit.and_then(|o| o.attack_limit.clone()),
        on_battlefield(MYSTIC_BARRIER),
    )
}

/// Three players, with a Grizzly Bears and `barriers` Mystic Barriers to cast.
fn game(barriers: &'static [&'static str], actions: &'static [Action]) -> Scenario {
    Scenario::new("attacks under Mystic Barrier")
        .seats(3)
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                GRIZZLY_BEARS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
            ],
        )
        .hand(P0, barriers)
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .library(P2, &[PLAINS; 3])
        .actions(actions)
}

#[test]
fn a_creature_names_the_barrier_that_keeps_it_from_one_opponent() {
    const ACTIONS: &[Action] = &[
        ME.casts(MYSTIC_BARRIER),
        Resolve,
        stack(1),
        Resolve,
        ME.chooses_named("Left"),
        ME.done_attacking(),
    ];
    let (limit, barriers) = last_limit(&game(&[MYSTIC_BARRIER], ACTIONS));
    assert_eq!(
        limit,
        Some(AttackLimitView {
            by: barriers,
            everyone: false
        })
    );
}

#[test]
fn two_barriers_with_different_directions_leave_no_opponent() {
    const ACTIONS: &[Action] = &[
        ME.casts(MYSTIC_BARRIER),
        Resolve,
        stack(1),
        Resolve,
        ME.chooses_named("Left"),
        ME.casts(MYSTIC_BARRIER),
        Resolve,
        stack(1),
        Resolve,
        ME.chooses_named("Right"),
        THEM.passes(),
    ];
    let (limit, barriers) = last_limit(&game(&[MYSTIC_BARRIER; 2], ACTIONS));
    assert_eq!(barriers.len(), 2);
    assert_eq!(
        limit,
        Some(AttackLimitView {
            by: barriers,
            everyone: true
        })
    );
}
