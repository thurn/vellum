//! How the players voted in the ballot whose end made an ability trigger.
//!
//! Implements: none. Stores the votes that a triggered ability names (see CR 701.38).

use super::{Cargo, CarriedObject, Fact, TriggerInfo};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _, UnsignedNumber as _};
use crate::player_set::PlayerSet;
use crate::state::State;

/// For one player, whose votes agreed with theirs and whose did not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VotesBeside {
    /// The player the others are compared with.
    pub player: Seat,
    /// Each other player with at least one vote for a choice `player` voted for.
    pub alike: PlayerSet,
    /// Each other player with at least one vote for a choice `player` didn't vote for. A player
    /// with votes of both kinds is in `alike` too.
    pub apart: PlayerSet,
}

impl<L: Layout> TriggerInfo<L> {
    /// What an ability triggered on when all it keeps of its event is the carried group `group`.
    #[must_use]
    pub fn of_group(group: L::Index) -> Self {
        Self {
            subject: group,
            ..Self::default()
        }
    }
}

impl<L: Layout> State<L> {
    /// Holds how the players of one ballot voted, as a group that every ability its end triggers
    /// names, copies of them included. The comparison is kept for every player, since a copy may
    /// have another controller than the original (see CR 707.10). Nothing adds to the group
    /// afterwards. Each player has a row for the votes like theirs even where there are none, so that
    /// the handle of a ballot in which nobody voted for anything is not free for another group.
    ///
    /// # Errors
    ///
    /// [`Full`] if there is no room for the rows.
    #[cold]
    #[inline(never)]
    pub fn carry_votes(&mut self, votes: &[VotesBeside]) -> Result<L::Index, Full> {
        let group = self.free_group()?;
        for beside in votes {
            for (what, players) in [
                (Fact::VotedAlike(beside.player), beside.alike),
                (Fact::VotedApart(beside.player), beside.apart),
            ] {
                if players.is_empty() && what == Fact::VotedApart(beside.player) {
                    continue;
                }
                self.carried_objects.push(CarriedObject {
                    group,
                    entrant: L::Count::from(players.bits()),
                    what: Cargo::Fact(what),
                    ..CarriedObject::default()
                })?;
            }
        }
        debug_assert!(self.carried_objects.iter().any(|row| row.group == group));
        Ok(group)
    }

    /// The other players in the ballot that the ability with `info` carries who voted for a choice
    /// `you` voted for, or, unless `alike`, for one that `you` didn't vote for. Nobody, for an
    /// ability that carries no ballot.
    pub fn carried_voters(&self, info: TriggerInfo<L>, you: Seat, alike: bool) -> PlayerSet {
        let wanted = if alike {
            Fact::VotedAlike(you)
        } else {
            Fact::VotedApart(you)
        };
        if !info.carries_group() {
            return PlayerSet::NOBODY;
        }
        (self.carried_objects.iter())
            .find(|row| row.group == info.subject && row.what == Cargo::Fact(wanted))
            .map_or(PlayerSet::NOBODY, |row| {
                PlayerSet::from_bits(row.entrant.to_u8_saturating())
            })
    }
}
