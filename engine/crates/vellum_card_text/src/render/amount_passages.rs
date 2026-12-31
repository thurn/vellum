//! Sentences about an amount or a card name that an instruction chooses, which the clauses
//! written one at a time would not say.

use super::Ctx;
use crate::effect::{Amount, Condition, Effect, Objects, Players};
use crate::{ChosenKind, Duration, Filter, Modification, Zone};

impl Ctx {
    /// "Choose a card name. Target opponent reveals X cards at random from their hand. Then
    /// that player discards all cards with that name revealed this way."
    pub(super) fn named_card_revealed_at_random(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let &[
            Effect::ChooseValue {
                player: Players::You,
                kind: ChosenKind::CardName,
                among: None,
            },
            Effect::ChooseRandomUpTo {
                among:
                    Objects::InZoneOf {
                        zone: Zone::Hand,
                        players: &Players::Target(spec),
                        filter: Filter::Any,
                    },
                count: Amount::X,
            },
            Effect::Reveal(Objects::Those),
            Effect::DiscardCards(Objects::Matching(
                Objects::Those,
                Filter::Chosen(ChosenKind::CardName),
            )),
        ] = effects
        else {
            return None;
        };
        let player = self.target(spec)?;
        Some(vec![
            "choose a card name".to_owned(),
            format!("{player} reveals X cards at random from their hand"),
            "then that player discards all cards with that name revealed this way".to_owned(),
        ])
    }

    /// "Target player chooses a card name, then reveals the top card of their library. If that
    /// card has the chosen name, that player puts it into their hand. If it doesn't, the player
    /// puts it into their graveyard."
    pub(super) fn top_card_against_the_chosen_name(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let &[
            Effect::ChooseValue {
                player: Players::Target(spec),
                kind: ChosenKind::CardName,
                among: None,
            },
            Effect::Reveal(Objects::LibraryTop {
                players: Players::Target(whose),
                count: Amount::Fixed(1),
            }),
            Effect::If {
                condition: Condition::HasChosenName(Objects::Those),
                then: Effect::ReturnToHand(Objects::Those),
                otherwise: Some(Effect::PutIntoGraveyard(Objects::Those)),
            },
        ] = effects
        else {
            return None;
        };
        if spec != *whose {
            return None;
        }
        let player = self.target(spec)?;
        Some(vec![
            format!("{player} chooses a card name, then reveals the top card of their library"),
            "if that card has the chosen name, that player puts it into their hand".to_owned(),
            "if it doesn't, the player puts it into their graveyard".to_owned(),
        ])
    }

    /// "Look at the top five cards of target player's library. You may then have that player
    /// shuffle that library."
    pub(super) fn may_shuffle_what_was_looked_at(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            look @ Effect::LookAt {
                cards:
                    Objects::LibraryTop {
                        players: Players::Target(looked),
                        ..
                    },
                ..
            },
            Effect::May {
                player: Players::You,
                effect,
            },
        ] = effects
        else {
            return None;
        };
        if !matches!(**effect, Effect::Shuffle { player: Players::Target(spec) } if spec == *looked)
        {
            return None;
        }
        let mut clauses = self.effect(look);
        clauses.push("you may then have that player shuffle that library".to_owned());
        Some(clauses)
    }

    /// "This creature's base toughness becomes equal to 1 plus the power of target creature",
    /// and "This creature's power becomes the toughness of target creature minus 1 until end of
    /// turn, and its toughness becomes 1 plus the power of that creature": base numbers read
    /// from a target as the ability resolves
    /// ([CR 613.4b](https://yawgatog.com/resources/magic-rules/#R6134b)).
    pub(super) fn base_becomes_read_from_target(
        &mut self,
        objects: Objects,
        modification: Modification,
        duration: Duration,
    ) -> Option<String> {
        if objects != Objects::This {
            return None;
        }
        match modification {
            // "Change this creature's base toughness to 1 plus the number of creature cards in
            // your graveyard": a number fixed as the ability resolves, and kept.
            Modification::SetBaseToughness(&Amount::Plus(n, &count @ Amount::Count(_)))
                if duration == Duration::Indefinite =>
            {
                let count = self.amount(count);
                Some(format!(
                    "{}'s base toughness becomes equal to {n} plus {count}",
                    self.this
                ))
            }
            Modification::SetBaseToughness(&Amount::Plus(n, &Amount::Power(of))) => {
                let of = self.objects(of);
                Some(format!(
                    "{}'s base toughness becomes equal to {n} plus the power of {of}",
                    self.this
                ))
            }
            Modification::SetBasePt(
                &Amount::Difference(&Amount::Toughness(of), &Amount::Fixed(less)),
                &Amount::Plus(n, &Amount::Power(same)),
            ) if of == same && duration == Duration::EndOfTurn => {
                let of = self.objects(of).replacen(
                    "blocking or blocked by",
                    "blocking or being blocked by",
                    1,
                );
                Some(format!(
                    "{}'s power becomes the toughness of {of} minus {less} until end of turn, \
                     and its toughness becomes {n} plus the power of that creature",
                    self.this
                ))
            }
            _ => None,
        }
    }
}
