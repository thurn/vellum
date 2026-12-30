//! Triggers on the end of a vote: "whenever players finish voting"
//! ([`crate::card::TriggerEvent::VotingFinished`]).
//!
//! Implements: none. The trigger module declares the rules of trigger events (CR 603.2).

use vellum_kernel::state::VotesBeside;

use super::match_built;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::MatchedEvent;
use crate::state::State;
use crate::table::GameTable;

/// Matches the end of a ballot in which the players voted as `votes` says, all of them known to
/// every player, against the abilities that trigger once players finish voting (see
/// [CR 603.2c]): "An ability triggers only once each time its trigger event occurs." Callers gate
/// this on [`crate::table::Capability::WatchesVotes`].
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
#[cold]
#[inline(never)]
pub(crate) fn finished<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    votes: &[VotesBeside],
) -> Result<(), Full> {
    let votes = s.carry_votes(votes)?;
    match_built(s, t, &MatchedEvent::VotingFinished { votes })
}
