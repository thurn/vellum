//! "Choose a land of each basic land type", "choose a card name. Target opponent guesses ...",
//! "flip a coin until you lose a flip or choose to stop flipping" and "put that many +1/+1
//! counters or charge counters on an artifact you control".

use std::fmt::Write as _;

use super::Ctx;
use super::filters::Kind;
use super::votes::SECRET_PAIR;
use super::words::{list, with_article};
use crate::characteristics::BasicLandTypes;
use crate::effect::{Amount, Arrival, ChoiceEffect, CounterChoice, Effect, Objects, Players};
use crate::filter::Filter;

impl Ctx {
    #[allow(clippy::too_many_lines, reason = "one arm per choice")]
    pub(super) fn later_choice(&mut self, choice: &ChoiceEffect) -> String {
        match *choice {
            ChoiceEffect::ChooseOneOfEach { among, .. } => {
                let basic = |filter: &Filter| matches!(filter, Filter::SubtypeWord(w) if BasicLandTypes::of_subtype(w.printed()).is_some());
                if among.len() == 5 && among.iter().all(basic) {
                    return "choose a land of each basic land type".to_owned();
                }
                let each: Vec<String> = (among.iter())
                    .map(|&filter| {
                        let kind = Kind::Permanent;
                        self.noun(filter, kind).indefinite(kind)
                    })
                    .collect();
                format!("choose {}", list(&each, "and"))
            }
            ChoiceEffect::NameCardOpponentGuessesInHand { guesser } => {
                let guesser = self.player(guesser);
                format!(
                    "choose a card name. {guesser} guesses whether a card with that name is in \
                     your hand. you may reveal your hand. if you do and your opponent guessed \
                     wrong, draw a card"
                )
            }
            ChoiceEffect::VoteForOne { among } => self.votes_for_one(among),
            ChoiceEffect::VoteForCards { among, then } => self.votes_for_cards(among, then),
            ChoiceEffect::LookThenOffer { first, second } => {
                let card = Kind::Card(None);
                let first = self.noun(first, card).indefinite(card);
                let second = self.noun(second, card).indefinite(card);
                format!(
                    "look at the top card of your library. If it's {first}, you may put it onto \
                     the battlefield. If it's {second}, you may reveal it and put it into your \
                     hand. Otherwise, you may put it into your graveyard"
                )
            }
            ChoiceEffect::TemptWithTokens { token, count } => {
                let tokens = self.created_tokens(token, count, Arrival::NONE);
                format!(
                    "each opponent may create {tokens}. For each opponent who does, create {tokens}"
                )
            }
            ChoiceEffect::OfferTokensTogether { token, count } => {
                let tokens = self.created_tokens(token, count, Arrival::NONE);
                format!(
                    "each opponent may create {tokens}. For each opponent who does, you create \
                     {tokens}"
                )
            }
            ChoiceEffect::WithOpponent { eligible, then } => self.with_opponent(eligible, then),
            ChoiceEffect::SecretCreatureVote => Self::secret_creature_vote(),
            ChoiceEffect::SecretCreaturePair => SECRET_PAIR.to_owned(),
            ChoiceEffect::SecretPlayerVote { opponent, you } => {
                self.secret_player_vote(opponent, you)
            }
            ChoiceEffect::SecretVoteForPlayers { then } => self.secret_votes_for_players(then),
            ChoiceEffect::SecretVoteForCreatures { among, then } => {
                self.secret_votes_for_creatures(among, then)
            }
            ChoiceEffect::SecretBinary {
                options,
                unanimous,
                mixed_first,
            } => self.secret_binary(options, unanimous, mixed_first),
            ChoiceEffect::CollectOptions {
                players,
                chooser,
                options,
                effects,
            } => self.collected(players, chooser, options, effects),
            ChoiceEffect::FlipUntilLossOrStop { rewards } => self.flip_or_stop(rewards),
            ChoiceEffect::Counters(CounterChoice::PutChosenCounterKind {
                objects,
                kinds,
                count,
            }) => {
                let counted = match *count {
                    Amount::AllCounters(&of) => Some(of),
                    _ => None,
                };
                let lead = match counted {
                    Some(of) => {
                        let of = self.objects(of);
                        format!("if {of} had counters on it, put that many")
                    }
                    None => format!("put {}", self.amount(*count)),
                };
                let kinds: Vec<String> = (kinds.iter())
                    .map(|kind| format!("{} counters", kind.name()))
                    .collect();
                let on = self.one_of(*objects);
                format!("{lead} {} on {on}", list(&kinds, "or"))
            }
            ChoiceEffect::Counters(CounterChoice::MoveChosenCounters { from, to, one }) => {
                self.move_chosen_counters(from, to, one)
            }
            ChoiceEffect::Counters(CounterChoice::SpreadChosenKind {
                from,
                to,
                absent_only,
            }) => self.spread_chosen_kind(from, to, absent_only),
            ChoiceEffect::Counters(CounterChoice::SubstituteEachKind {
                among,
                onto,
                instead,
            }) => {
                let among = self.several(among, false);
                self.plural = false;
                let onto = self.objects(onto);
                let instead = with_article(&format!("{} counter", instead.name()));
                format!(
                    "for each kind of counter on {among}, you may put your choice of {instead} or \
                     a counter of that kind on {onto}"
                )
            }
            _ => unreachable!("`choice` sends only these here"),
        }
    }

    /// "Move a counter from this artifact onto that creature", or "move any number of
    /// counters from among creatures you control onto that creature".
    fn move_chosen_counters(&mut self, from: Objects, to: Objects, one: bool) -> String {
        if one {
            let from = self.objects(from);
            let to = self.objects(to);
            return format!("move a counter from {from} onto {to}");
        }
        let from = self.several(from, false);
        self.plural = false;
        let to = self.objects(to);
        format!("move any number of counters from among {from} onto {to}")
    }

    /// "Choose a counter on a permanent you control. Put a counter of that kind on target
    /// permanent you control if it doesn't have a counter of that kind on it", or "choose a
    /// kind of counter on a creature you control. Put a counter of that kind on each other
    /// creature you control".
    fn spread_chosen_kind(&mut self, from: Objects, to: Objects, absent_only: bool) -> String {
        let from = self.one_of(from);
        if absent_only {
            let to = self.objects(to);
            return format!(
                "choose a counter on {from}. Put a counter of that kind on {to} if it doesn't \
                 have a counter of that kind on it"
            );
        }
        let to = match to {
            Objects::All { filter, .. } => {
                let noun = self.noun(filter, Kind::Permanent);
                format!("each other {}", noun.singular(Kind::Permanent))
            }
            _ => self.objects(to),
        };
        format!("choose a kind of counter on {from}. Put a counter of that kind on {to}")
    }

    /// One clause for each reward that does something, in the order of the wins it takes.
    fn flip_or_stop(&mut self, rewards: [&Effect; 3]) -> String {
        let this = self.objects(Objects::This);
        let mut text = format!(
            "flip a coin until you lose a flip or choose to stop flipping. If you lose a flip, \
             {this} has no effect"
        );
        let wins = [
            "one or more flips",
            "two or more flips",
            "three or more flips",
        ];
        for (wins, reward) in wins.into_iter().zip(rewards) {
            let done = self.effect(reward).join(". ");
            if !done.is_empty() {
                let _ = write!(text, ". If you win {wins}, {done}");
            }
        }
        text
    }

    /// "For each [against], create [a token]. Each of those tokens fights a different one of those
    /// creatures."
    pub(super) fn fight_paired_tokens(
        &mut self,
        token: &'static crate::CardDef,
        against: Objects,
    ) -> Vec<String> {
        let each = match against {
            Objects::All { filter, .. } => self
                .noun(filter, Kind::Permanent)
                .singular_counted(Kind::Permanent),
            _ => self.objects(against),
        };
        let made = self.tokens(token, crate::Amount::Fixed(1));
        vec![format!(
            "for each {each}, create {made}. Each of those tokens fights a different one of those \
             creatures"
        )]
    }
}

impl Ctx {
    /// "Choose an opponent who controls more lands than you. [Then what is done about them]."
    fn with_opponent(&mut self, eligible: Players, then: &Effect) -> String {
        let opponent = match eligible {
            Players::OpponentsControllingMore(types) => {
                let what = self
                    .noun(Filter::Types(types), Kind::Permanent)
                    .plural(Kind::Permanent);
                format!("an opponent who controls more {what} than you")
            }
            _ => "an opponent".to_owned(),
        };
        let done = self.effect(then);
        let done: Vec<String> = (done.iter())
            .map(|sentence| {
                // "You and that player each sacrifice a creature": the two named players each
                // choose their own, which these cards don't say.
                let sentence = sentence
                    .replace("the chosen player", "that player")
                    .replace(" of their choice", "");
                super::words::capitalized(&sentence)
            })
            .collect();
        format!("choose {opponent}. {}", done.join(". "))
    }
}
