//! The text of choices that return or sacrifice a constrained set of cards: one of each
//! permanent type, a total power, "the other" of targets chosen at random, and what enters
//! changed after a choice in each graveyard.

use super::Ctx;
use super::filters::Kind;
use super::words::{capitalized, colors_in_pair_order, keywords, list, number};
use crate::effect::{Amount, ChoiceEffect, Effect, LibraryPosition, Objects, PickLimit, Players};
use crate::{Modification, PutTo, Zone};

impl Ctx {
    /// The pairs of this module.
    pub(super) fn constrained_pair(&mut self, effect: &Effect, next: &Effect) -> Option<String> {
        self.lose_per_returned(effect, next)
            .or_else(|| self.sacrifice_then_reveal_as_many(effect, next))
            .or_else(|| self.each_graveyard_put_changed(effect, next))
            .or_else(|| self.random_of_targets_and_the_other(effect, next))
            .or_else(|| self.random_card_returned_to_battlefield(effect, next))
    }

    /// "For each permanent type, return ... . You lose 3 life for each card returned this way."
    fn lose_per_returned(&mut self, effect: &Effect, next: &Effect) -> Option<String> {
        let (
            &Effect::Choice(
                returned @ ChoiceEffect::ReturnByPermanentType {
                    player: Players::You,
                },
            ),
            &Effect::LoseLife {
                player: Players::You,
                amount: Amount::Times(each, &Amount::ThatMany),
            },
        ) = (effect, next)
        else {
            return None;
        };
        let returned = self.effect(&Effect::Choice(returned)).join(". ");
        Some(format!(
            "{returned}. you lose {each} life for each card returned this way"
        ))
    }

    /// "Sacrifice X Zombies, then reveal cards from the top of your library until you reveal a
    /// number of Zombie creature cards equal to the number of Zombies sacrificed this way. Put
    /// those cards onto the battlefield and the rest on the bottom of your library in a random
    /// order."
    fn sacrifice_then_reveal_as_many(&mut self, effect: &Effect, next: &Effect) -> Option<String> {
        let (
            &Effect::SacrificeChosen {
                player: Players::You,
                filter,
                count: Amount::X,
                ..
            },
            &Effect::RevealUntilCounted {
                player: Players::You,
                filter: found,
                count: Amount::ThatMany,
                then,
            },
        ) = (effect, next)
        else {
            return None;
        };
        if then.found != (PutTo::Battlefield { tapped: false }) {
            return None;
        }
        let sacrificed = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
        let kind = Kind::Card(None);
        let cards = self.noun(found, kind).plural(kind);
        Some(format!(
            "sacrifice X {sacrificed}, then reveal cards from the top of your library until you \
             reveal a number of {cards} equal to the number of {sacrificed} sacrificed this way. \
             put those cards onto the battlefield and the rest on the bottom of your library in \
             a random order"
        ))
    }

    /// "For each player, choose a creature card in that player's graveyard. Put those cards onto
    /// the battlefield under your control. They're black Zombies in addition to their other
    /// colors and types and they gain decayed."
    fn each_graveyard_put_changed(&mut self, effect: &Effect, next: &Effect) -> Option<String> {
        let (
            &Effect::Choice(choice @ ChoiceEffect::ChooseCardInEachGraveyard { .. }),
            &Effect::PutOntoBattlefield(onto),
        ) = (effect, next)
        else {
            return None;
        };
        let [
            Modification::AddColorWords(colors),
            Modification::AddSubtypeWord(word),
            Modification::AddKeywords(gained),
            Modification::Grant(_),
        ] = onto.changed
        else {
            return None;
        };
        if onto.objects != Objects::Those || onto.under != Some(Players::You) {
            return None;
        }
        let chosen = self.effect(&Effect::Choice(choice)).join(". ");
        let colors = list(&colors_in_pair_order(colors.read(&self.words)), "and");
        let word = word.read(&self.words).name();
        let changed = format!(
            "they're {colors} {word}s in addition to their other colors and types and they gain {}",
            list(&keywords(*gained), "and")
        );
        self.plural = true;
        Some(format!(
            "{chosen}. put those cards onto the battlefield under your control. {}",
            capitalized(&changed)
        ))
    }

    /// "Return two of them at random to the battlefield and put the other on the bottom of your
    /// library", of targets: those not chosen go to the bottom before the chosen ones return.
    fn random_of_targets_and_the_other(
        &mut self,
        effect: &Effect,
        next: &Effect,
    ) -> Option<String> {
        let (
            &Effect::ChooseRandomUpTo {
                among: among @ Objects::Target(spec),
                count: Amount::Fixed(count),
            },
            &Effect::PutIntoLibrary {
                objects: Objects::ExceptThose(rest),
                position: LibraryPosition::Bottom,
            },
        ) = (effect, next)
        else {
            return None;
        };
        let targets = self.targets.get(spec.index())?;
        if *rest != among || targets.count != count.checked_add(1)? {
            return None;
        }
        // The targets are named first, in a sentence of their own.
        let named = self.objects(among);
        Some(format!(
            "choose {named}. return {} of them at random to the battlefield and put the other on \
             the bottom of your library",
            number(count)
        ))
    }

    /// "Return a Zombie creature card at random from your graveyard to the battlefield."
    fn random_card_returned_to_battlefield(
        &mut self,
        effect: &Effect,
        next: &Effect,
    ) -> Option<String> {
        let (
            &Effect::ChooseAtRandom(Objects::InZoneOf {
                zone: Zone::Graveyard,
                players: &Players::You,
                filter,
            }),
            &Effect::ReturnToBattlefield(Objects::Those),
        ) = (effect, next)
        else {
            return None;
        };
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        let kind = Kind::Card(None);
        let card = self.noun(filter, kind).indefinite(kind);
        Some(format!(
            "return {card} at random from your graveyard to the battlefield"
        ))
    }

    /// The return after [`Ctx::random_of_targets_and_the_other`] said it.
    pub(super) fn said_with_the_other(previous: Option<&Effect>, effect: &Effect) -> bool {
        matches!(
            (previous, effect),
            (
                Some(&Effect::PutIntoLibrary {
                    objects: Objects::ExceptThose(left),
                    position: LibraryPosition::Bottom,
                }),
                &Effect::ReturnToBattlefield(Objects::ExceptThose(returned)),
            ) if left == returned
        )
    }

    /// "You may sacrifice up to three Zombies. When you sacrifice one or more Zombies this way,
    /// each opponent sacrifices that many creatures of their choice."
    pub(super) fn sacrifice_up_to_then_reflexive(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let &[
            Effect::ChooseCards {
                player: Players::You,
                among:
                    among @ Objects::All {
                        zone: Zone::Battlefield,
                        ..
                    },
                count: Amount::Fixed(most @ 1..=254),
                limit: PickLimit::UpTo,
                ..
            },
            Effect::Sacrifice(Objects::Those),
            Effect::Reflexive {
                condition: Some(_),
                ability,
                carrying: Some(&Amount::ThatMany),
                object: None,
            },
        ] = effects
        else {
            return None;
        };
        // A player sacrifices only what they control (see CR 701.21a), which goes unsaid.
        let what = self.several(among, true).replacen(" you control", "", 1);
        self.plural = true;
        let mut clauses = vec![format!("you may sacrifice up to {} {what}", number(most))];
        clauses.extend(self.reflexive_led(
            &format!("you sacrifice one or more {what} this way"),
            ability,
            false,
        ));
        Some(clauses)
    }
}
