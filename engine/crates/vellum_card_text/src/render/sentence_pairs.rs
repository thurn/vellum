//! Sentences that Oracle text says of two instructions together.

use super::Ctx;
use super::filters::Kind;
use super::words::number;
use crate::effect::{Effect, Objects, Players};
use crate::{Amount, Condition, CounterKind, Filter, Found, Zone};

impl Ctx {
    /// "Look at the top card of target player's library. You may put it into their graveyard":
    /// the one card just looked at is "it", and its owner was just named.
    pub(super) fn may_bury_what_was_looked_at(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            look @ Effect::LookAt {
                cards:
                    looked @ Objects::LibraryTop {
                        players: Players::Target(_),
                        count: Amount::Fixed(1),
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
        if !matches!(**effect, Effect::PutIntoGraveyard(put) if put == *looked) {
            return None;
        }
        let mut clauses = self.effect(look);
        clauses.push("you may put it into their graveyard".to_owned());
        Some(clauses)
    }

    /// "For each player who controlled a permanent destroyed this way, search your library for
    /// ... Put those cards onto the battlefield tapped, then shuffle." With no such player
    /// there is no search and no shuffle, which the condition around the search says.
    pub(super) fn searches_for_each_who_lost_one(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            destroy,
            Effect::If {
                condition: Condition::AnyWasControlledBy(Objects::Those, Players::EachPlayer),
                then: search @ Effect::Search { .. },
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        let mut clauses = self.effect(destroy);
        let mut searched = self.effect(search);
        let first = searched.first_mut()?;
        let bare = first.replacen(" for each player who controlled any of them", "", 1);
        if bare == *first {
            return None;
        }
        *first = format!("for each player who controlled a permanent destroyed this way, {bare}");
        clauses.append(&mut searched);
        Some(clauses)
    }

    /// "Search your library for a Plains card. If [condition], you may search your library for
    /// an additional Plains card. Reveal those cards, put them into your hand, then shuffle":
    /// one search, for up to two cards where the condition holds and for one where it doesn't.
    pub(super) fn searches_for_an_additional_card(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<String> {
        let &Effect::Search {
            player: Players::You,
            filter,
            count: Amount::Fixed(2),
            found: Found::RevealToHand,
        } = then
        else {
            return None;
        };
        if !matches!(
            otherwise,
            Some(&Effect::Search {
                player: Players::You,
                filter: one,
                count: Amount::Fixed(1),
                found: Found::RevealToHand,
            }) if one == filter
        ) {
            return None;
        }
        let kind = Kind::Card(None);
        let card = self.noun(filter, kind);
        let (one, noun) = (card.indefinite(kind), card.singular(kind));
        let condition = self.condition(condition);
        Some(format!(
            "search your library for {one}. If {condition}, you may search your library for an \
             additional {noun}. Reveal those cards, put them into your hand, then shuffle"
        ))
    }

    /// "Discard any number of creature cards. For each card discarded this way, put two +1/+1
    /// counters on this creature": the cards are chosen, discarded and then counted.
    pub(super) fn counters_for_each_card_discarded(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            Effect::Choose {
                player: Players::You,
                among:
                    Objects::InZoneOf {
                        zone: Zone::Hand,
                        players: Players::You,
                        filter,
                    },
                prompt,
                optional: true,
                ..
            },
            Effect::DiscardCards(Objects::Those),
            Effect::AddCounters {
                objects: Objects::This,
                kind: CounterKind::PlusOne,
                count: Amount::Times(each, &Amount::ThatMany),
            },
        ] = effects
        else {
            return None;
        };
        if prompt.most != u16::MAX || *filter == Filter::Any {
            return None;
        }
        let kind = Kind::Card(Some(Zone::Hand));
        let cards = self.noun(*filter, kind).plural(kind);
        Some(vec![
            format!("discard any number of {cards}"),
            format!(
                "for each card discarded this way, put {} +1/+1 counters on {}",
                number(*each),
                self.this
            ),
        ])
    }
}
