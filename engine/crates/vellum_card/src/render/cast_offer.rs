//! The offer to cast a card as an ability resolves ([`crate::Effect::MayCast`]): "you may cast
//! that card without paying its mana cost", "you may cast a noncreature spell from your hand".

use super::filters::{Kind, zone_name};
use super::{Ctx, EachObject};
use crate::effect::{Amount, Effect, Objects, Players};
use crate::filter::Filter;

/// How text names the one card an exile-until instruction stopped at.
pub(super) const FOUND_CARD: &str = "that card";

impl Ctx {
    /// "You may cast [card]", without paying its mana cost where `free`, and only within the
    /// mana value `free_below` sets.
    pub(super) fn cast_offer(
        &mut self,
        player: Players,
        card: Objects,
        free: bool,
        free_below: Option<Amount>,
    ) -> Vec<String> {
        self.may = true;
        vec![self.clause(player, ("cast", "casts"), |c| {
            let mut cast = c.spell_offered(card);
            if free {
                cast.push_str(" without paying its mana cost");
            }
            match free_below {
                // "If that spell's mana value is 4 or less" (Beseech the Mirror): Oracle names
                // the largest mana value allowed.
                Some(Amount::Fixed(below)) if below > 0 => {
                    format!("{cast} if that spell's mana value is {} or less", below - 1)
                }
                Some(below) => {
                    let limit = c.amount(below);
                    format!("{cast} if the spell's mana value is less than {limit}")
                }
                None => cast,
            }
        })]
    }

    /// What is cast: one card by its name in the text, or of a group of cards one spell, "a
    /// noncreature spell from your hand", "an Ally spell from among cards you own exiled with
    /// this creature" (see CR 601.2a).
    fn spell_offered(&mut self, card: Objects) -> String {
        match card {
            Objects::ExceptThose(&Objects::ExiledWithThis) => {
                format!("a spell from among {}", self.objects(card))
            }
            Objects::ExiledWithThis if self.linked_this_way => {
                "a spell from among cards exiled this way".to_owned()
            }
            Objects::InZoneOf {
                zone,
                players,
                filter,
            } => {
                let spell = self.noun(filter, Kind::Spell).indefinite(Kind::Spell);
                let owner = self.possessive(*players);
                format!("{spell} from {owner} {}", zone_name(zone))
            }
            Objects::Matching(&Objects::ExiledWithThis, filter) => {
                let (filter, yours) = without_owned(filter);
                let spell = self.spell_of(filter);
                let own = if yours { " you own" } else { "" };
                format!(
                    "{spell} from among cards{own} exiled with {}",
                    self.objects(Objects::This)
                )
            }
            _ => self.objects(card),
        }
    }

    /// "An Ally spell": one spell that passes every one of `filters`.
    fn spell_of(&mut self, filters: Vec<Filter>) -> String {
        let mut noun = self.noun(Filter::Any, Kind::Spell);
        for filter in filters {
            self.add(&mut noun, filter, Kind::Spell);
        }
        noun.indefinite(Kind::Spell)
    }

    /// "If you don't cast that card this way, put it into your hand."
    pub(super) fn unless_cast(&mut self, card: Objects, then: &Effect) -> Vec<String> {
        let named = self.objects(card);
        // The condition has named the card, so the instruction says "it".
        let yours = self.each.as_ref().is_some_and(|each| each.yours);
        let saved = self.each.replace(EachObject {
            yours,
            reference: "it",
        });
        let mut clauses = self.effect(then);
        self.each = saved;
        super::clauses::prefix(
            &mut clauses,
            &format!("if you don't cast {named} this way, "),
        );
        clauses
    }
}

/// The parts of `filter` other than "you own", and whether it has that part.
fn without_owned(filter: Filter) -> (Vec<Filter>, bool) {
    const YOU_OWN: Filter = Filter::Owned(&Players::You);
    let parts = match filter {
        Filter::All(parts) => parts.to_vec(),
        other => vec![other],
    };
    let count = parts.len();
    let rest: Vec<Filter> = parts.into_iter().filter(|&part| part != YOU_OWN).collect();
    let yours = rest.len() < count;
    (rest, yours)
}
