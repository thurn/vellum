//! A move that a condition splits in two: the definition writes one instruction per outcome,
//! and Oracle text says the move once and then what the condition changes.

use super::Ctx;
use super::arrival::arrival_counters;
use super::filters::Kind;
use super::words::with_article;
use crate::effect::{Amount, Condition, Effect, Objects, Players, PutOnto};
use crate::filter::Filter;
use crate::{Found, Types};

impl Ctx {
    /// "You may search your library for an artifact card, reveal it, then shuffle. Put that
    /// card into your hand if you control an Assassin. Otherwise, put that card on top of your
    /// library.": an offer of one of two searches that differ only in where the card goes.
    pub(super) fn may_search_then_place(&mut self, effect: &Effect) -> Option<Vec<String>> {
        let &Effect::If {
            condition,
            then:
                &Effect::Search {
                    player: Players::You,
                    filter,
                    count: Amount::Fixed(1),
                    found: Found::RevealToHand,
                },
            otherwise:
                Some(&Effect::Search {
                    player: Players::You,
                    filter: same_filter,
                    count: Amount::Fixed(1),
                    found: Found::RevealOnTopAfterShuffle,
                }),
        } = effect
        else {
            return None;
        };
        if filter != same_filter {
            return None;
        }
        let kind = Kind::Card(None);
        let card = with_article(&self.noun(filter, kind).singular(kind));
        let condition = self.condition(condition);
        Some(vec![
            format!("you may search your library for {card}, reveal it, then shuffle"),
            format!("put that card into your hand if {condition}"),
            "otherwise, put that card on top of your library".to_owned(),
        ])
    }

    /// "Return target historic permanent card from your graveyard to the battlefield. It
    /// enters with two additional +1/+1 counters on it if it's a creature.": one target put
    /// onto the battlefield, with counters only if it is a creature card.
    pub(super) fn counters_if_creature(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let Condition::Is(objects, Filter::Types(Types::CREATURE)) = condition else {
            return None;
        };
        let (&Effect::PutOntoBattlefield(grown), Some(plain @ &Effect::PutOntoBattlefield(put))) =
            (then, otherwise)
        else {
            return None;
        };
        let without = PutOnto {
            counters: &[],
            ..*grown
        };
        // "It" is one target.
        let Objects::Target(spec) = objects else {
            return None;
        };
        if self.target_is_plural(spec)
            || put.objects != objects
            || *put != without
            || grown.counters.is_empty()
        {
            return None;
        }
        let counters = arrival_counters(grown.counters);
        let (number, kind) = counters.split_once(' ')?;
        let number = if number == "a" { "an" } else { number };
        let mut clauses = self.effect(plain);
        clauses.push(format!(
            "it enters with {number} additional {kind} on it if it's a creature"
        ));
        Some(clauses)
    }
}
