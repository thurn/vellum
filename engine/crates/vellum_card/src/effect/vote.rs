//! Votes ([`ChoiceEffect::Vote`]): how many options one may have, and how an instruction says it
//! holds one. And votes for objects ([`ChoiceEffect::VoteForOne`]).

use super::{ChoiceEffect, Effect, Objects};

impl ChoiceEffect {
    /// The most options a [`ChoiceEffect::Vote`] has: a resolution keeps a tally for each.
    pub const MOST_VOTE_OPTIONS: usize = 4;
}

impl Effect {
    /// "Starting with you, each player votes for [options]", then `then` with the votes
    /// ([`ChoiceEffect::Vote`]).
    pub const fn vote(options: &'static [&'static str], then: &'static Effect) -> Effect {
        Effect::Choice(ChoiceEffect::Vote { options, then })
    }

    /// "Starting with you, each player votes for a [one of `among`]"
    /// ([`ChoiceEffect::VoteForOne`]). The next instruction reads "each [object] with the most votes
    /// or tied for most votes" as [`Objects::Those`].
    pub const fn vote_for_one(among: Objects) -> Effect {
        Effect::Choice(ChoiceEffect::VoteForOne { among })
    }

    /// How many options this instruction has the players vote among, if it is a vote.
    pub(crate) const fn votes_among(&self) -> Option<usize> {
        if let Effect::Choice(ChoiceEffect::Vote { options, .. }) = self {
            Some(options.len())
        } else {
            None
        }
    }
}
