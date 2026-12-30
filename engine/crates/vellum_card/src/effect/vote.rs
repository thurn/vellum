//! Votes ([`ChoiceEffect::Vote`], [`ChoiceEffect::SecretVote`]): how many options one may have, and how an instruction says it
//! holds one. And votes for objects ([`ChoiceEffect::VoteForOne`]), what players vote for or
//! choose in secret ([`ChoiceEffect::asks_in_secret`]), and mana that the players pay together
//! ([`ChoiceEffect::JoinMana`]). And one answer for each player, which is no vote
//! ([`ChoiceEffect::CollectOptions`]).

use super::{ChoiceEffect, Effect, Objects, Players};
use crate::Filter;

/// What received the votes of the ballot that an instruction follows, which
/// [`crate::Amount::VotesReceived`] counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VotedFor {
    /// It follows no ballot whose votes an amount counts for each recipient.
    Nothing,
    Players,
    Creatures,
}

impl ChoiceEffect {
    /// The most options a [`ChoiceEffect::Vote`] has: a resolution keeps a tally for each.
    pub const MOST_VOTE_OPTIONS: usize = 4;

    /// The most answers a [`ChoiceEffect::CollectOptions`] has: a resolution keeps the players who
    /// gave each.
    pub const MOST_COLLECTED: usize = 4;

    /// The instructions of a [`ChoiceEffect::CollectOptions`], one for each answer.
    #[must_use]
    pub const fn after_collected(&self) -> Option<&'static [Effect]> {
        if let ChoiceEffect::CollectOptions { effects, .. } = *self {
            Some(effects)
        } else {
            None
        }
    }

    /// Whether players secretly vote ([`ChoiceEffect::SecretVote`],
    /// [`ChoiceEffect::SecretCreatureVote`], [`ChoiceEffect::SecretPlayerVote`],
    /// [`ChoiceEffect::SecretVoteForPlayers`], [`ChoiceEffect::SecretVoteForCreatures`]) or secretly
    /// choose one of two words ([`ChoiceEffect::SecretBinary`]), one of a few numbers
    /// ([`ChoiceEffect::SecretNumbers`]) or a permanent ([`ChoiceEffect::SecretSelections`],
    /// [`ChoiceEffect::SecretCreaturePair`]), so no other player learns any answer until all are
    /// revealed together.
    #[must_use]
    pub const fn asks_in_secret(&self) -> bool {
        matches!(
            self,
            ChoiceEffect::SecretVote { .. }
                | ChoiceEffect::SecretCreatureVote
                | ChoiceEffect::SecretPlayerVote { .. }
                | ChoiceEffect::SecretVoteForPlayers { .. }
                | ChoiceEffect::SecretVoteForCreatures { .. }
                | ChoiceEffect::SecretBinary { .. }
                | ChoiceEffect::SecretNumbers { .. }
                | ChoiceEffect::SecretSelections { .. }
                | ChoiceEffect::SecretCreaturePair
        )
    }

    /// The one instruction done once the players have voted ([`ChoiceEffect::Vote`],
    /// [`ChoiceEffect::SecretVote`], [`ChoiceEffect::VoteForCards`],
    /// [`ChoiceEffect::SecretVoteForPlayers`], [`ChoiceEffect::SecretVoteForCreatures`]) or paid
    /// ([`ChoiceEffect::JoinMana`]), or for each vote ([`ChoiceEffect::ForEachVote`]) or for each
    /// creature chosen in order ([`ChoiceEffect::ModifyInChosenOrder`]).
    #[must_use]
    pub const fn after_votes(&self) -> Option<&'static Effect> {
        if let ChoiceEffect::Vote { then, .. }
        | ChoiceEffect::SecretVote { then, .. }
        | ChoiceEffect::VoteForCards { then, .. }
        | ChoiceEffect::SecretVoteForPlayers { then }
        | ChoiceEffect::SecretVoteForCreatures { then, .. }
        | ChoiceEffect::ForEachVote { then, .. }
        | ChoiceEffect::JoinMana { then }
        | ChoiceEffect::ModifyInChosenOrder { then, .. } = *self
        {
            Some(then)
        } else {
            None
        }
    }

    /// The instructions that follow the reveal of a [`ChoiceEffect::SecretPlayerVote`] or a
    /// [`ChoiceEffect::SecretBinary`], in the order of its fields. A place it does not use does
    /// nothing.
    #[must_use]
    pub const fn after_reveal(&self) -> Option<[&'static Effect; 3]> {
        if let ChoiceEffect::SecretPlayerVote { opponent, you } = *self {
            Some([opponent, you, &Effect::NOTHING])
        } else if let ChoiceEffect::SecretBinary {
            unanimous: [first, second],
            mixed_first,
            ..
        } = *self
        {
            Some([first, second, mixed_first])
        } else {
            None
        }
    }
}

impl Effect {
    /// "Starting with you, each player votes for [options]", then `then` with the votes
    /// ([`ChoiceEffect::Vote`]): each player in turn order, starting with the ability's
    /// controller, votes for one of `options` ([CR 701.38a]), and every player learns each vote
    /// before the next. `then` is carried out once all have voted and reads how many votes each
    /// option got ([`crate::Amount::Votes`]). An option is a word with no rules meaning
    /// ([CR 701.38b]). The definition check allows an ability one vote, among two to
    /// [`ChoiceEffect::MOST_VOTE_OPTIONS`] options.
    ///
    /// [CR 701.38a]: https://yawgatog.com/resources/magic-rules/#R70138a
    /// [CR 701.38b]: https://yawgatog.com/resources/magic-rules/#R70138b
    pub const fn vote(options: &'static [&'static str], then: &'static Effect) -> Effect {
        Effect::Choice(ChoiceEffect::Vote { options, then })
    }

    /// "For each [option] vote, [then]" ([`ChoiceEffect::ForEachVote`]), in what a vote's `then`
    /// does: once for each vote for the option at `option`, in turn order of the voters from the
    /// active player ([CR 101.4]). The outcome is that of all of them together, so an instruction
    /// after it reads every object chosen this way, each once, as [`Objects::Those`].
    /// [`Players::ThatPlayer`] in it is that vote's voter, so a player with several votes for the
    /// option ([CR 701.38d]) is named once for each. An amount that only needs how many there were
    /// reads [`crate::Amount::Votes`]. The definition check allows it only within such a vote.
    /// Expropriate, Elrond of the White Council.
    ///
    /// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
    /// [CR 701.38d]: https://yawgatog.com/resources/magic-rules/#R70138d
    pub const fn for_each_vote(option: u8, then: &'static Effect) -> Effect {
        Effect::Choice(ChoiceEffect::ForEachVote { option, then })
    }

    /// "Each player secretly votes for [options], then those votes are revealed", then `then` with
    /// the votes ([`ChoiceEffect::SecretVote`]). The players vote in the order of a public vote
    /// ([`Effect::vote`]), and nobody learns another's vote until everyone has voted. It is the
    /// first instruction of its ability, so that a state dealt for one player can hide the votes
    /// of the others. Truth or Consequences.
    pub const fn secret_vote(options: &'static [&'static str], then: &'static Effect) -> Effect {
        Effect::Choice(ChoiceEffect::SecretVote { options, then })
    }

    /// "Starting with you, each player votes for a [one of `among`]"
    /// ([`ChoiceEffect::VoteForOne`]): each player in turn order, starting with the ability's
    /// controller, votes for one of the objects ([CR 701.38a]), and every player learns each vote
    /// before the next. `among` is read for the controller, whoever votes, so "a permanent you
    /// don't control" may be the voter's own. Nobody votes where there is no such object. The next
    /// instruction reads "each [object] with the most votes or tied for most votes" as
    /// [`Objects::Those`].
    ///
    /// [CR 701.38a]: https://yawgatog.com/resources/magic-rules/#R70138a
    pub const fn vote_for_one(among: Objects) -> Effect {
        Effect::Choice(ChoiceEffect::VoteForOne { among })
    }

    /// "Starting with you, each player votes for a [matching] card in your graveyard", then `then`
    /// with the tally ([`ChoiceEffect::VoteForCards`]): each player in turn order, starting with
    /// the ability's controller, votes publicly for one matching card in the controller's
    /// graveyard ([CR 701.38a]). `then` reads the tied leaders through [`Objects::VoteLeaders`].
    ///
    /// [CR 701.38a]: https://yawgatog.com/resources/magic-rules/#R70138a
    pub const fn vote_for_cards(among: Filter, then: &'static Effect) -> Effect {
        Effect::Choice(ChoiceEffect::VoteForCards { among, then })
    }

    /// "Each player secretly votes for up to one creature, then those votes are revealed"
    /// ([`ChoiceEffect::SecretCreatureVote`]). The outcome is each creature with the most votes or
    /// tied for most votes, or nothing (`did = false`) if no creature got votes.
    pub const fn secret_creature_vote() -> Effect {
        Effect::Choice(ChoiceEffect::SecretCreatureVote)
    }

    /// "Each player secretly votes for another player, then those votes are revealed. For each vote
    /// an opponent received, `opponent`. For each vote you received, `you`."
    /// ([`ChoiceEffect::SecretPlayerVote`]): each player in turn order, starting with the
    /// ability's controller, votes for a player other than themselves ([CR 701.38a]), and no one
    /// learns a vote until all are cast. Nobody may abstain. `opponent` is done once for each vote
    /// for an opponent, who is [`crate::Players::ThatPlayer`] in it, and then `you` once for each
    /// vote for the controller.
    ///
    /// [CR 701.38a]: https://yawgatog.com/resources/magic-rules/#R70138a
    pub const fn secret_player_vote(opponent: &'static Effect, you: &'static Effect) -> Effect {
        Effect::Choice(ChoiceEffect::SecretPlayerVote { opponent, you })
    }

    /// "Each player secretly votes for a player, then those votes are revealed", then `then` with the
    /// votes ([`ChoiceEffect::SecretVoteForPlayers`]): each player in turn order, starting with the
    /// ability's controller, votes for any player, themselves included ([CR 701.38a]), and no one
    /// learns a vote until all are cast. Nobody may abstain. `then` reads how many votes
    /// [`Players::ThatPlayer`] received as [`crate::Amount::VotesReceived`], and names "each player
    /// who received no votes" as [`crate::NumberRank::NoVotes`]. It is the first instruction of its
    /// ability. Círdan the Shipwright.
    ///
    /// [CR 701.38a]: https://yawgatog.com/resources/magic-rules/#R70138a
    pub const fn secret_vote_for_players(then: &'static Effect) -> Effect {
        Effect::Choice(ChoiceEffect::SecretVoteForPlayers { then })
    }

    /// "Each player secretly votes for a [creature `among` describes], then those votes are
    /// revealed", then `then` with the votes ([`ChoiceEffect::SecretVoteForCreatures`]): each player
    /// in turn order, starting with the ability's controller, votes for one of the creatures on the
    /// battlefield ([CR 701.38a]), and no one learns a vote until all are cast. `among` is read for
    /// the controller, whoever votes, so "a creature you don't control" may be the voter's own.
    /// Nobody may abstain, and nobody votes where there is no such creature.
    ///
    /// `then` reads "each creature with one or more votes" as [`Objects::Those`], and how many votes
    /// [`Objects::Each`] of them received as [`crate::Amount::VotesReceived`]. It is the first
    /// instruction of its ability. Trap the Trespassers.
    ///
    /// [CR 701.38a]: https://yawgatog.com/resources/magic-rules/#R70138a
    pub const fn secret_vote_for_creatures(among: Filter, then: &'static Effect) -> Effect {
        Effect::Choice(ChoiceEffect::SecretVoteForCreatures { among, then })
    }

    /// "Each opponent secretly chooses [one of `options`], then the choices are revealed. If each
    /// opponent chose [the first], `unanimous[0]`. If each opponent chose [the second],
    /// `unanimous[1]`. Otherwise, `mixed_first`." ([`ChoiceEffect::SecretBinary`]). It is no
    /// vote: the opponents choose in turn order from the active player ([CR 101.4]), and no one
    /// learns a choice until all are made. `mixed_first` names "each opponent who chose [the
    /// first]" as [`crate::NumberRank::ChoseFirst`].
    ///
    /// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
    pub const fn secret_binary(
        options: [&'static str; 2],
        unanimous: [&'static Effect; 2],
        mixed_first: &'static Effect,
    ) -> Effect {
        Effect::Choice(ChoiceEffect::SecretBinary {
            options,
            unanimous,
            mixed_first,
        })
    }

    /// "Join forces — Starting with you, each player may pay any amount of mana. [`then`], where X is
    /// the total amount of mana paid this way" ([`ChoiceEffect::JoinMana`]): each player in turn
    /// order, starting with the ability's controller, chooses an amount and pays it before the next
    /// is asked ([CR 608.2d], [CR 101.4]), and every player learns it. One who can pay nothing is not
    /// asked, and paid zero. `then` is carried out once, even for a total of zero, and reads the
    /// total as [`super::Amount::ThatMany`]. Minds Aglow.
    ///
    /// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    pub const fn join_mana(then: &'static Effect) -> Effect {
        Effect::Choice(ChoiceEffect::JoinMana { then })
    }

    /// "[Players] each secretly choose [a number from 1 through `max`]. Then those choices are
    /// revealed" ([`ChoiceEffect::SecretNumbers`]): each of `players` chooses in turn order from
    /// the active player ([CR 101.4]), and no one learns a number until all are chosen. The
    /// instruction did something when two or more players chose and their numbers are all the
    /// same, so a [`crate::Condition::Did`] after it reads "if they match". It is the first
    /// instruction of its ability, and `players` are you and a target player, each player or
    /// each opponent. Expert-Level Safe.
    ///
    /// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
    pub const fn secret_numbers(players: Players, max: u8) -> Effect {
        Effect::Choice(ChoiceEffect::SecretNumbers { players, max })
    }

    /// "[Choosers] each secretly choose [one of these permanents]. Then those choices are revealed"
    /// ([`ChoiceEffect::SecretSelections`]): each chooser privately picks a permanent, then reveal
    /// the set. The choosers are asked in turn order from the active player ([CR 101.4]) among the
    /// same permanents, and no one learns a choice until all are made. It is no vote: each must
    /// choose, and nothing that changes votes changes it ([CR 608.2d]).
    ///
    /// The permanents chosen are "those" ([`Objects::Those`]) of the next instruction, each once
    /// even where several chose it. Where there is none to choose, nobody is asked. It is the
    /// first instruction of its ability, and `choosers` are you and a target player, each player
    /// or each opponent. Negan, the Cold-Blooded.
    ///
    /// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    pub const fn secret_selections(choosers: Players, among: Objects) -> Effect {
        Effect::Choice(ChoiceEffect::SecretSelections { choosers, among })
    }

    /// "Each player secretly chooses a creature they control and a creature they don't control. Then
    /// those choices are revealed" ([`ChoiceEffect::SecretCreaturePair`]). Each player in turn order
    /// from the active player ([CR 101.4]) makes both choices before the next is asked, and no one
    /// learns a choice until all are made. A player with no creature of one kind to choose chooses
    /// only the other ([CR 608.2d]): "The player can't choose an option that's illegal or
    /// impossible".
    ///
    /// The creatures chosen are "those" ([`Objects::Those`]) of the next instruction, each once
    /// even where several players chose it. It is the first instruction of its ability. Call to the
    /// Void.
    ///
    /// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    pub const fn secret_creature_pair() -> Effect {
        Effect::Choice(ChoiceEffect::SecretCreaturePair)
    }

    /// Records one answer for each player of `players`, then performs each option for its
    /// respondents ([`ChoiceEffect::CollectOptions`]). The players are taken in turn order from the
    /// active player ([CR 101.4]). Where `chooser` is the same players each answers for themselves,
    /// and otherwise the one player it names answers for every one of them. Every player learns an
    /// answer before the next is given. It is no vote, so nothing that changes votes changes it.
    ///
    /// Then the instruction of `effects` at the place of each option is carried out, in the order
    /// written ([CR 608.2c]), and names the players with that answer as
    /// [`crate::NumberRank::Chose`], as the instructions after this one still do. An option that
    /// nobody has is passed over. With one option there are two `effects`: "each opponent may
    /// [investigate]. Each opponent who doesn't loses 1 life". Each is then asked yes or no, and the
    /// second is for those who decline.
    ///
    /// The definition check allows an ability one, of at most [`ChoiceEffect::MOST_COLLECTED`]
    /// options.
    ///
    /// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
    /// [CR 608.2c]: https://yawgatog.com/resources/magic-rules/#R6082c
    pub const fn collect_options(
        players: Players,
        chooser: Players,
        options: &'static [&'static str],
        effects: &'static [Effect],
    ) -> Effect {
        Effect::Choice(ChoiceEffect::CollectOptions {
            players,
            chooser,
            options,
            effects,
        })
    }

    /// What receives the votes that the body of this instruction may count
    /// ([`crate::Amount::VotesReceived`]).
    pub(crate) const fn votes_for(&self) -> VotedFor {
        if let Effect::Choice(ChoiceEffect::SecretVoteForPlayers { .. }) = self {
            VotedFor::Players
        } else if let Effect::Choice(ChoiceEffect::SecretVoteForCreatures { .. }) = self {
            VotedFor::Creatures
        } else {
            VotedFor::Nothing
        }
    }

    /// How many options this instruction has the players vote among, if it is a vote.
    pub(crate) const fn votes_among(&self) -> Option<usize> {
        if let Effect::Choice(
            ChoiceEffect::Vote { options, .. } | ChoiceEffect::SecretVote { options, .. },
        ) = self
        {
            Some(options.len())
        } else {
            None
        }
    }
}
