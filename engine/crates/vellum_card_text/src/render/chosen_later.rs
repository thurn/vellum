//! "Choose a land of each basic land type", "choose a card name. Target opponent guesses ...",
//! "flip a coin until you lose a flip or choose to stop flipping" and "put that many +1/+1
//! counters or charge counters on an artifact you control".

use std::fmt::Write as _;

use super::Ctx;
use super::filters::Kind;
use super::words::list;
use crate::characteristics::BasicLandTypes;
use crate::characteristics::Keywords;
use crate::continuous::{Duration, Modification};
use crate::effect::{Amount, Arrival, ChoiceEffect, Effect, NumberRank, Objects, Players};
use crate::filter::Filter;

impl Ctx {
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
            ChoiceEffect::SecretCreatureVote => Self::secret_creature_vote(),
            ChoiceEffect::SecretPlayerVote { opponent, you } => {
                self.secret_player_vote(opponent, you)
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
            ChoiceEffect::PutChosenCounterKind {
                objects,
                kinds,
                count,
            } => {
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
            _ => unreachable!("`choice` sends only these here"),
        }
    }

    /// "Each opponent chooses fame or fortune. For each player who chose fame, [do this]. For
    /// each player who chose fortune, [do that]."
    pub(super) fn split_opponents(
        &mut self,
        [first, second]: [&str; 2],
        [with_first, with_second]: [&Effect; 2],
    ) -> String {
        let with_first = match self.takes_one_of_each(with_first) {
            Some(said) => said,
            None => self.effect(with_first).join(". "),
        };
        let with_second = match self.once_for_each(with_second) {
            Some(said) => said,
            None => self.effect(with_second).join(". "),
        };
        format!(
            "each opponent chooses {first} or {second}. For each player who chose {first}, \
             {with_first}. For each player who chose {second}, {with_second}"
        )
    }

    /// "Gain control of a creature that player controls until end of turn. Untap those creatures
    /// and they gain haste until end of turn": one of each player's, chosen and then taken.
    fn takes_one_of_each(&mut self, effect: &Effect) -> Option<String> {
        let &Effect::Sequence(
            &[
                Effect::Choice(ChoiceEffect::ChooseOneForEachPlayer {
                    players: Players::WithNumber(NumberRank::ChoseFirst),
                    among,
                    ..
                }),
                Effect::Modify {
                    objects: Objects::Those,
                    modifications: &[Modification::Control],
                    duration: Duration::EndOfTurn,
                },
                Effect::Untap(Objects::Those),
                Effect::Modify {
                    objects: Objects::Those,
                    modifications: &[Modification::AddKeywords(Keywords::HASTE)],
                    duration: Duration::EndOfTurn,
                },
            ],
        ) = effect
        else {
            return None;
        };
        let kind = Kind::Permanent;
        let noun = self.noun(among, kind);
        Some(format!(
            "gain control of {} that player controls until end of turn. Untap those {} and they \
             gain haste until end of turn",
            noun.indefinite(kind),
            noun.plural(kind)
        ))
    }

    /// "You draw a card and create a Treasure token", once for each player who chose a word.
    fn once_for_each(&mut self, effect: &Effect) -> Option<String> {
        let &Effect::Sequence(
            &[
                Effect::Draw {
                    player: Players::You,
                    count: Amount::PlayerCount(drawers),
                },
                Effect::CreateTokens {
                    player: Players::You,
                    token,
                    count: Amount::PlayerCount(makers),
                    arrival,
                },
            ],
        ) = effect
        else {
            return None;
        };
        let fortune = Players::WithNumber(NumberRank::ChoseSecond);
        if drawers != fortune || makers != fortune {
            return None;
        }
        let tokens = self.created_tokens(token, Amount::Fixed(1), arrival);
        Some(format!("you draw a card and create {tokens}"))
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
