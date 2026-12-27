//! Extra turns in the Effects store ([CR 500.7]): "Some effects can give a player extra
//! turns. They do this by adding the turns directly after the specified turn." An entry
//! ([`super::Payload::ExtraTurn`]) is on the player who takes the turn. Every effect in the
//! card pool adds its turn after the current one, so the entries waiting are the turns
//! directly after it, and the one created last comes first ([CR 500.7]: "The most recently
//! created turn will be taken first."). [`State::begin_turn`] takes that entry and begins
//! its player's turn; with none, the turn order goes on. An extra turn that follows a player's
//! next turn becomes such an entry only as that turn begins ([`super::control`]).
//!
//! [CR 500.7]: https://yawgatog.com/resources/magic-rules/#R5007
//!
//! Implements: CR 500.7

use std::cell::Cell;

use super::{Affects, Effects, Kinds, Payload};
use crate::ids::Seat;
use crate::layout::Layout;
#[cfg(doc)]
use crate::state::State;

type TurnTrigger<L> = crate::stack::AbilityRef<L, crate::stack::TriggeredAbility>;

/// An extra turn that waits to begin.
#[derive(Clone, Copy)]
pub(crate) struct ExtraTurn<L: Layout> {
    /// Who takes it.
    pub(crate) player: Seat,
    /// The ability that will trigger in it.
    pub(crate) trigger: Option<TurnTrigger<L>>,
    /// The rule that is changed for every player during it, with the card that says so.
    pub(crate) rule: Option<(L::Card, crate::rule_changes::RuleId)>,
}

impl<L: Layout> Effects<L> {
    /// The next extra turn from newest to oldest, with any ability that will trigger in it and
    /// any rule changed during it.
    pub(crate) fn next_extra_turn(&self) -> Option<(usize, ExtraTurn<L>)> {
        self.extra_turns().next()
    }

    /// Every extra turn that waits, from newest to oldest ([`Self::next_extra_turn`]).
    pub(crate) fn extra_turns(&self) -> impl Iterator<Item = (usize, ExtraTurn<L>)> + '_ {
        self.of(Kinds::EXTRA_TURN)
            .iter()
            .enumerate()
            .rev()
            .filter_map(|(index, entry)| match (entry.affected, entry.payload) {
                (Affects::Player(player), Payload::ExtraTurn(trigger, rule)) => {
                    let rule = rule.map(|rule| (entry.source, rule));
                    Some((
                        index,
                        ExtraTurn {
                            player,
                            trigger,
                            rule,
                        },
                    ))
                }
                _ => None,
            })
    }

    /// Removes the newest extra turn from the schedule, whether it begins or is skipped.
    /// Under [CR 500.7]: "The most recently created turn will be taken first."
    ///
    /// [CR 500.7]: https://yawgatog.com/resources/magic-rules/#R5007
    #[inline]
    pub(crate) fn take_extra_turn(&mut self) -> Option<ExtraTurn<L>> {
        if self.kinds.0 & Kinds::EXTRA_TURN == 0 {
            return None;
        }
        self.cold_take_extra_turn()
    }

    #[cold]
    #[inline(never)]
    fn cold_take_extra_turn(&mut self) -> Option<ExtraTurn<L>> {
        let (index, extra) = self.next_extra_turn()?;
        let at = Cell::new(0);
        self.end(|_| {
            let i = at.get();
            at.set(i + 1);
            i != index
        });
        Some(extra)
    }
}

#[cfg(test)]
mod tests {
    use crate::ids::{CardId, CardIx, Seat};
    use crate::layout::Small;
    use crate::profile::Profile;
    use crate::state::{Continuous, Duration, State};

    /// Gives `player` an extra turn after the current one.
    fn extra_turn(s: &mut State<Small>, player: Seat) {
        s.start_effect(
            CardIx::FIRST,
            Continuous::ExtraTurn(player, None, None),
            Duration::Indefinite,
        )
        .unwrap();
    }

    /// Begins turns until `n` have begun, and returns each one's active player.
    fn turns(s: &mut State<Small>, n: usize) -> Vec<Seat> {
        let t = crate::rule_changes::fixtures::table();
        (0..n).map(|_| s.begin_turn(&t).unwrap()).collect()
    }

    /// CR 500.7: an extra turn comes directly after the current turn, and the turn order
    /// then goes on from the turn it was added after.
    #[test]
    fn an_extra_turn_comes_directly_after_the_current_one() {
        let mut s = State::<Small>::empty(Profile::EXACT);
        let t = crate::rule_changes::fixtures::table();
        s.set_starting_player(Seat::P0);
        s.begin_turn(&t).unwrap();
        extra_turn(&mut s, Seat::P0);
        assert_eq!(turns(&mut s, 3), [Seat::P0, Seat::P1, Seat::P0]);
        assert!(s.effects().is_empty(), "the turn took the effect");
        assert_eq!(s.turn().number(), 4);

        // An extra turn for the opponent: they take two turns in a row, then the order goes
        // on from theirs.
        extra_turn(&mut s, Seat::P1);
        assert_eq!(turns(&mut s, 3), [Seat::P1, Seat::P1, Seat::P0]);
    }

    /// A turn is extra if an effect gave it, whoever takes it, and the turn after it in turn order
    /// is not. A regular turn that follows a skipped one is not extra either.
    #[test]
    fn only_a_turn_that_an_effect_gave_is_an_extra_turn() {
        let mut s = State::<Small>::empty(Profile::EXACT);
        let t = crate::rule_changes::fixtures::table();
        s.set_starting_player(Seat::P0);
        let next = |s: &mut State<Small>| {
            let player = s.begin_turn(&t).unwrap();
            (player, s.turn().is_extra_turn())
        };
        assert_eq!(next(&mut s), (Seat::P0, false));
        extra_turn(&mut s, Seat::P1);
        extra_turn(&mut s, Seat::P0);
        assert_eq!(next(&mut s), (Seat::P0, true));
        assert_eq!(next(&mut s), (Seat::P1, true));
        assert_eq!(next(&mut s), (Seat::P1, false));
        s.skip_turn();
        assert_eq!(next(&mut s), (Seat::P1, false));
    }

    /// CR 500.7: "The most recently created turn will be taken first." An extra turn
    /// created during an extra turn comes before those still waiting, and after them all
    /// the turn order goes on from the last turn that was not extra.
    #[test]
    fn the_most_recently_created_turn_is_taken_first() {
        let mut s = State::<Small>::empty(Profile::EXACT);
        let t = crate::rule_changes::fixtures::table();
        s.set_starting_player(Seat::P0);
        s.begin_turn(&t).unwrap();
        extra_turn(&mut s, Seat::P1);
        extra_turn(&mut s, Seat::P0);
        assert_eq!(s.begin_turn(&t).unwrap(), Seat::P0);
        extra_turn(&mut s, Seat::P0);
        assert_eq!(turns(&mut s, 4), [Seat::P0, Seat::P1, Seat::P1, Seat::P0]);
    }
}
