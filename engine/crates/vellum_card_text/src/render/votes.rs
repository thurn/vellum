//! "Starting with you, each player votes for past or present" ([`crate::ChoiceEffect::Vote`]), and
//! what is done for each vote ([`crate::Amount::Votes`]). And "each player votes for a nonland
//! permanent you don't control" ([`crate::ChoiceEffect::VoteForOne`]).

use super::Ctx;
use super::words::{capitalized, list};
use crate::effect::{Amount, ChoiceEffect, Effect, Objects, Players};

impl Ctx {
    /// "Starting with you, each player votes for past or present. [What the votes do]."
    pub(super) fn votes(&mut self, options: &[&str], then: &Effect) -> String {
        let options: Vec<String> = options.iter().map(|&option| option.to_owned()).collect();
        let mut sentences = vec![format!(
            "starting with you, each player votes for {}",
            list(&options, "or")
        )];
        let mut rest = *then;
        if let Effect::Sequence([mill, damage, after @ ..]) = *then
            && let Some(sentence) = self.mills_for_damage(mill, damage)
        {
            sentences.push(sentence);
            rest = Effect::Sequence(after);
        }
        // What the votes exiled is "the exiled cards", since there may be one or none.
        let said = self.effect(&rest).into_iter();
        sentences.extend(said.map(|s| s.replace("play those cards", "play the exiled cards")));
        for sentence in &mut sentences[1..] {
            *sentence = capitalized(sentence);
        }
        sentences.join(". ")
    }

    /// "Starting with you, each player votes for a nonland permanent you don't control".
    pub(super) fn votes_for_one(&mut self, among: Objects) -> String {
        format!(
            "starting with you, each player votes for {}",
            self.one_of(among)
        )
    }

    /// "Each player secretly votes for up to one creature, then those votes are revealed".
    pub(super) fn secret_creature_vote() -> String {
        "each player secretly votes for up to one creature, then those votes are revealed"
            .to_owned()
    }

    /// "Each player secretly votes for up to one creature, then those votes are revealed. If no
    /// creature got votes, [then]. Otherwise, destroy each creature with the most votes or tied
    /// for most votes."
    pub(super) fn secret_creature_vote_result(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let &[
            Effect::Choice(ChoiceEffect::SecretCreatureVote),
            Effect::If {
                condition: crate::Condition::Not(&crate::Condition::Did),
                then,
                otherwise:
                    Some(Effect::Destroy {
                        objects: Objects::Those,
                        regeneration: crate::Regeneration::Allowed,
                    }),
            },
        ] = effects
        else {
            return None;
        };
        Some(vec![
            Self::secret_creature_vote(),
            format!("if no creature got votes, {}", self.effect(then).join(". ")),
            "otherwise, destroy each creature with the most votes or tied for most votes"
                .to_owned(),
        ])
    }

    /// "Starting with you, each player votes for [an object]. Exile each permanent with the most
    /// votes or tied for most votes."
    pub(super) fn most_voted_exiled(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            Effect::Choice(ChoiceEffect::VoteForOne { among }),
            Effect::Exile(Objects::Those),
        ] = effects
        else {
            return None;
        };
        let noun = match among {
            Objects::InZoneOf { zone, .. } | Objects::All { zone, .. }
                if zone != crate::Zone::Battlefield =>
            {
                "card"
            }
            _ => "permanent",
        };
        Some(vec![
            self.votes_for_one(among),
            format!("exile each {noun} with the most votes or tied for most votes"),
        ])
    }

    /// "You mill a card for each past vote, then [this] deals damage to each opponent equal to the
    /// total mana value of cards milled this way." It names "you", since each player voted.
    fn mills_for_damage(&mut self, mill: &Effect, damage: &Effect) -> Option<String> {
        let Effect::Mill {
            player: Players::You,
            count: Amount::Votes(_),
        } = mill
        else {
            return None;
        };
        let Effect::DealDamage {
            to,
            amount: Amount::ManaValue(Objects::Those),
        } = *damage
        else {
            return None;
        };
        let mill = self.effect(mill).join(". ");
        let (this, to) = (self.this_word(), self.recipients(to));
        Some(format!(
            "you {mill}, then {this} deals damage to {to} equal to the total mana value of cards \
             milled this way"
        ))
    }

    /// "Past vote": a vote for the option at `place` of the ability's vote.
    pub(super) fn vote_for(&self, place: u8) -> String {
        let options = self.ability.and_then(|ability| ability.vote_options());
        let option = options.and_then(|options| options.get(usize::from(place)));
        format!(
            "{} vote",
            option.expect("the ability's vote has the option")
        )
    }
}
