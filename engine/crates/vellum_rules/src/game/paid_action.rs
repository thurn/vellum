//! An action that a spell lets its controller pay for until end of turn, any number of times
//! ([`vellum_card::Trigger::paid_action`]): "Until end of turn, you may pay {1} any time you could
//! cast an instant. If you do, ...". It waits in the state's list of delayed abilities, and
//! [`super::cancel_delayed`] offers it and takes the payment.
//!
//! Implements: none. The special action's rule is declared by `game/cancel_delayed.rs`.

use vellum_card::{Behavior, Effect, Trigger};

use crate::fixed::Full;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::Sink;
use crate::stack::trigger;
use crate::state::{AttackTarget, DelayedTrigger, StackEntry, StackItem, State, TurnStep};
use crate::table::GameTable;

/// Whether paying for `d` carries out its effect rather than stopping it.
pub(super) fn is_one<L: Layout>(t: &GameTable, d: &DelayedTrigger<L>) -> bool {
    (trigger::ability(t, &d.of).trigger()).is_some_and(Trigger::is_paid_action)
}

/// Carries out the effect of the paid action `taken` now. It is on the stack only while this
/// function runs, where nobody can respond to it (see [CR 116.1]): "Special actions are actions a
/// player may take when they have priority that don't use the stack."
///
/// [CR 116.1]: https://yawgatog.com/resources/magic-rules/#R1161
#[cold]
#[inline(never)]
pub(super) fn carry_out<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    taken: &DelayedTrigger<L>,
) -> Result<(), Full> {
    let item = StackItem::Triggered {
        of: taken.of,
        info: taken.info,
    };
    s.put_on_stack(sink, StackEntry::new(item))?;
    crate::stack::resolve::immediate::carry_out_top(s, t, sink)
}

/// Whether a spell or ability on the stack deals damage to what `d` is about, or deals damage and
/// has no target, so that it may be dealt to anything.
pub fn threatened_by_stack<L: Layout>(s: &State<L>, t: &GameTable, d: &DelayedTrigger<L>) -> bool {
    s.stack().iter().any(|entry| {
        let deals = matches!(
            entry.ability_in(t).map(vellum_card::Ability::body),
            Some(Behavior::Data(effect))
                if effect.any(&|e| matches!(e, Effect::DealDamage { .. }))
        );
        deals
            && (entry.targets.is_empty()
                || entry.targets.iter().any(|target| match d.info.object {
                    Some(object) => target.as_object() == Some(object),
                    None => target.as_player() == Some(d.info.player()),
                }))
    })
}

/// Whether combat damage may be dealt to what `d` is about after this step: blockers are declared,
/// and it fights or is attacked.
fn threatened_by_combat<L: Layout>(s: &State<L>, d: &DelayedTrigger<L>) -> bool {
    if s.turn().step() != TurnStep::DeclareBlockers {
        return false;
    }
    let fights = (d.info.object).is_some_and(|object| {
        let object = s.object(object.slot);
        object.is_attacking() || object.is_blocking()
    });
    fights
        || s.battlefield()
            .iter()
            .filter_map(|&slot| s.object(slot).attack_target())
            .any(|target| match (target, d.info.object) {
                (AttackTarget::Player(seat), None) => seat == d.info.player(),
                (AttackTarget::Planeswalker(at) | AttackTarget::Battle(at), Some(object)) => {
                    at == object.slot
                }
                _ => false,
            })
}

/// Whether paying for the waiting ability at `at` is a reason to give its player priority where
/// they have nothing else to do. Stopping an ability always is. A paid action is one only while
/// damage to what it is about is on the way.
#[cold]
#[inline(never)]
pub(crate) fn worth_stopping_for<L: Layout>(s: &State<L>, t: &GameTable, at: L::Index) -> bool {
    let d = &s.delayed()[Into::<usize>::into(at)];
    !is_one(t, d) || threatened_by_stack(s, t, d) || threatened_by_combat(s, d)
}
