//! "Choose a land of each basic land type", "choose a card name. Target opponent guesses ...",
//! "flip a coin until you lose a flip or choose to stop flipping" and "put that many +1/+1
//! counters or charge counters on an artifact you control".

use std::fmt::Write as _;

use super::Ctx;
use super::filters::Kind;
use super::words::list;
use crate::characteristics::BasicLandTypes;
use crate::effect::{Amount, ChoiceEffect, Effect, Objects};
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
            ChoiceEffect::SecretCreatureVote => Self::secret_creature_vote(),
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
}
