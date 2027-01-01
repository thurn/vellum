//! A spell still being cast has no X until its caster announces it, which either seat's view
//! must not confuse with an X of 0.

use vellum_cards::names::{ISLAND, MIND_TWIST, SWAMP};
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_session::protocol::StackItem;

use crate::common::views;

#[test]
fn neither_seat_is_told_an_x_before_it_is_announced() {
    const CASTING: Scenario = Scenario::new("casting Mind Twist for nothing")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[MIND_TWIST])
        .battlefield(P0, &[SWAMP; 3])
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 6])
        .actions(&[
            Action::cast(P0, MIND_TWIST),
            Action::answer(P0, DecisionKind::X, Pick::Number { n: 0 }),
        ]);
    // The X of the spell on the stack in each seat's view, after each step of the cast.
    let said: Vec<_> = (views(&CASTING, |_, _, _| {}).iter())
        .filter_map(|seats| {
            let x = seats.each_ref().map(|view| match view.stack.last() {
                Some(StackItem::Spell { x, .. }) => Some(*x),
                _ => None,
            });
            Some([x[0]?, x[1]?])
        })
        .collect();
    assert_eq!(said, [[None, None], [Some(0), Some(0)]]);
}
