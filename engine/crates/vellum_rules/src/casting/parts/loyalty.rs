//! Paying a loyalty ability's cost ([CR 606.4]): counters put on its source or removed from it,
//! with what static abilities add to that cost.
//!
//! [CR 606.4]: https://yawgatog.com/resources/magic-rules/#R6064
//!
//! Implements: none. Pays a part as the enclosing module does (CR 606.4).

use super::{
    CounterKind, Full, Game, GameTable, Layout, RuleKind, Sink, State, ability_cost, counters, top,
};
use vellum_kernel::Number as _;

/// The loyalty counters that static abilities add to the cost of the ability on top of the
/// stack, for the player activating it. 0 once its source has left the battlefield.
pub(super) fn loyalty_added_to_top<L: Layout>(s: &State<L>, t: &GameTable) -> i64 {
    if t.rules_of(RuleKind::LoyaltyCost).is_empty() {
        return 0;
    }
    let entry = top(s);
    let source = entry.object().expect("an activated ability's source");
    if s.permanent(source).is_none() {
        return 0;
    }
    ability_cost::loyalty_added(s, t, entry.controller(), source.slot)
}

/// Pays `change`, the total loyalty cost of the ability on top of the stack: counters put on its
/// source, or removed from it, all at once.
pub(super) fn change_loyalty<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    change: i64,
) -> Result<(), Full> {
    let source = top(s).object().expect("an activated ability's source");
    let Some(source) = s.permanent(source) else {
        return Ok(());
    };
    if change == 0 {
        return Ok(());
    }
    let amount = L::Count::try_from_u64(change.unsigned_abs()).ok_or(Full::here())?;
    let game = &mut Game::new(s, t, sink);
    if change > 0 {
        // A cost puts these counters, not an effect, so a replacement of only the counters an
        // effect puts does not apply.
        let by = counters::Putter::other(game.state.controller(source.slot()));
        counters::add(game, source, CounterKind::Loyalty, amount, by)
    } else {
        counters::remove(game, source, CounterKind::Loyalty, amount)
    }
}
