//! "Each opponent chooses money, friends, or secrets", "for each player, choose friend or foe" and
//! "each opponent may investigate. Each opponent who doesn't loses 1 life"
//! ([`crate::ChoiceEffect::CollectOptions`]).

use super::Ctx;
use super::filters::Kind;
use super::words::{capitalized, list};
use crate::KeywordEffect;
use crate::characteristics::Keywords;
use crate::continuous::{Duration, Modification};
use crate::effect::{Amount, ChoiceEffect, Effect, NumberRank, Objects, Players};

impl Ctx {
    /// The choice, and then a sentence for what each answer does.
    pub(super) fn collected(
        &mut self,
        players: Players,
        chooser: Players,
        options: &[&str],
        effects: &[Effect],
    ) -> String {
        let who = self.player(players);
        let mut said = Vec::with_capacity(effects.len() + 1);
        let mut answers = effects;
        if options.len() == 1 {
            // "Each opponent may investigate": what the first answer does is the offer itself.
            let offered = Players::WithNumber(NumberRank::Chose(0));
            match *effects {
                [
                    Effect::Keyword(&KeywordEffect::Investigate { player, count, .. }),
                    ref declined @ ..,
                ] if player == offered => {
                    self.may = true;
                    said.push(self.investigate(players, count));
                    self.may = false;
                    answers = declined;
                }
                [
                    Effect::ForEachPlayer {
                        players: they,
                        effect,
                        ..
                    },
                    ref declined @ ..,
                ] if they == offered => {
                    self.may = true;
                    said.extend(self.for_each_player(players, effect));
                    self.may = false;
                    answers = declined;
                }
                _ => said.push(format!("{who} may {}", options[0])),
            }
        } else {
            let options: Vec<String> = options.iter().map(|&option| option.to_owned()).collect();
            let options = list(&options, "or");
            said.push(if chooser == players {
                format!("{who} chooses {options}")
            } else {
                format!("for {who}, choose {options}")
            });
        }
        for (place, effect) in (0_u8..).zip(answers) {
            if let Some(sentence) = self.own_permanent(effect) {
                said.push(sentence);
            } else if let Some(does) = self
                .takes_one_of_each(effect, place)
                .or_else(|| self.once_for_each(effect, place))
            {
                let option = options[usize::from(place)];
                said.push(format!("for each player who chose {option}, {does}"));
            } else {
                said.extend(self.effect(effect));
            }
        }
        for sentence in &mut said[1..] {
            *sentence = capitalized(sentence);
        }
        said.join(". ")
    }

    /// "Each friend creates a token that's a copy of a creature they control", "each foe returns a
    /// creature they control to its owner's hand": each chooses one, and then all are acted on.
    pub(super) fn own_permanent(&mut self, effect: &Effect) -> Option<String> {
        let &Effect::Sequence(
            &[
                Effect::Choice(ChoiceEffect::EachChoosesOwn { players, among }),
                acts,
            ],
        ) = effect
        else {
            return None;
        };
        let who = self.player(players);
        let what = self
            .noun(among, Kind::Permanent)
            .indefinite(Kind::Permanent);
        match acts {
            Effect::Choice(ChoiceEffect::CreateCopiesForControllers { of: Objects::Those }) => {
                Some(format!(
                    "{who} creates a token that's a copy of {what} they control"
                ))
            }
            Effect::ReturnToHand(Objects::Those) => Some(format!(
                "{who} returns {what} they control to its owner's hand"
            )),
            _ => None,
        }
    }

    /// "Gain control of a creature that player controls until end of turn. Untap those creatures
    /// and they gain haste until end of turn": one of each player's with the answer at `place`,
    /// chosen and then taken.
    fn takes_one_of_each(&mut self, effect: &Effect, place: u8) -> Option<String> {
        let &Effect::Sequence(
            &[
                Effect::Choice(ChoiceEffect::ChooseOneForEachPlayer {
                    players: Players::WithNumber(NumberRank::Chose(of)),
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
        if of != place {
            return None;
        }
        let kind = Kind::Permanent;
        let noun = self.noun(among, kind);
        Some(format!(
            "gain control of {} that player controls until end of turn. Untap those {} and they \
             gain haste until end of turn",
            noun.indefinite(kind),
            noun.plural(kind)
        ))
    }

    /// "You draw a card and create a Treasure token", once for each player with the answer at
    /// `place`.
    fn once_for_each(&mut self, effect: &Effect, place: u8) -> Option<String> {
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
        let group = Players::WithNumber(NumberRank::Chose(place));
        if drawers != group || makers != group {
            return None;
        }
        let tokens = self.created_tokens(token, Amount::Fixed(1), arrival);
        Some(format!("you draw a card and create {tokens}"))
    }

    /// "The number of opponents who investigated this way".
    pub(super) fn count_with_answer(&mut self, place: u8) -> String {
        let who = self.with_answer(place);
        let who = who.strip_prefix("each ").unwrap_or(&who);
        let (noun, did) = who.split_once(' ').unwrap_or((who, ""));
        format!("the number of {noun}s {did}").trim_end().to_owned()
    }

    /// The players with the answer at `place` of the ability's choice: "each player who chose
    /// money", "each friend" where another player chose it for them, and "each opponent who
    /// investigated this way" or "each opponent who doesn't" of a yes or no.
    pub(super) fn with_answer(&mut self, place: u8) -> String {
        let collected = self.ability.and_then(|ability| ability.collected_options());
        let (players, chooser, options) = collected.expect("the ability has players answer");
        if let &[option] = options {
            let who = self.player(players);
            return if place == 0 {
                let ending = if option.ends_with('e') { "d" } else { "ed" };
                format!("{who} who {option}{ending} this way")
            } else {
                format!("{who} who doesn't")
            };
        }
        let option = (options.get(usize::from(place))).expect("the choice has the option");
        if chooser == players {
            format!("each player who chose {option}")
        } else {
            format!("each {option}")
        }
    }
}
