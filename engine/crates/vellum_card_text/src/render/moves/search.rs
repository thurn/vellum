//! The words of a library search that the place of what it finds needs more than a phrase
//! for: by mana value, by card type, or one card of each of several kinds.

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::{list, with_article};
use crate::effect::{ByType, Found, Players, PutTo};
use crate::filter::Filter;

impl Ctx {
    /// "Put it onto the battlefield if its mana value is 2 or less. Otherwise, put it into
    /// your hand", of a card found and sorted ([`Found::Sorted`]).
    pub(super) fn sorted(
        &mut self,
        player: Players,
        (put, it): (&str, &str),
        most: i8,
        (then, otherwise): (PutTo, PutTo),
    ) -> String {
        let first = self.put_to(player, then);
        let second = self.put_to(player, otherwise);
        format!(
            "{put} {it} {first} if its mana value is {most} or less. Otherwise, {put} {it} {second}"
        )
    }

    /// "Put it onto the battlefield tapped if it's a land card. Otherwise, put it into your
    /// hand", of a card found and placed by its type ([`Found::ByType`]).
    pub(super) fn by_type(
        &mut self,
        player: Players,
        (put, it): (&str, &str),
        places: &ByType,
    ) -> String {
        let kind = Kind::Card(None);
        let card = with_article(&self.noun(Filter::Types(places.types), kind).singular(kind));
        let first = self.put_to(player, places.matching);
        let second = self.put_to(player, places.otherwise);
        format!("{put} {it} {first} if it's {card}. Otherwise, {put} {it} {second}")
    }

    /// "A card named Magnifying Glass and/or a card named Thinking Cap": up to one card of each
    /// of `kinds`, of a search of several zones.
    pub(super) fn one_of_each_of(&mut self, kinds: &[Filter]) -> String {
        let card = Kind::Card(None);
        let kinds: Vec<String> = (kinds.iter())
            .map(|&kind| with_article(&self.noun(kind, card).singular(card)))
            .collect();
        kinds.join(" and/or ")
    }

    /// A search for one card of each of `kinds`: "your library for a black card, a green
    /// card, and a blue card. Put those cards into your graveyard, then shuffle". `None` for
    /// any other search.
    pub(super) fn one_of_each(
        &mut self,
        player: Players,
        kinds: &[Filter],
        found: Found,
    ) -> Option<String> {
        let (reveal, into) = match found {
            Found::RevealOneOfEachToHand => ("Reveal those cards, put them", "hand"),
            Found::OneOfEach(PutTo::Graveyard) => ("Put those cards", "graveyard"),
            Found::OneOfEach(_) => ("Put those cards", "hand"),
            Found::DifferentNamesOpponentSplit { .. }
            | Found::DifferentNamesOntoBattlefieldTapped
            | Found::OntoBattlefieldTappedWithoutShuffle
            | Found::ToHand
            | Found::ItToHand
            | Found::RevealToHand
            | Found::OntoBattlefield
            | Found::ThatCardOntoBattlefield
            | Found::OntoBattlefieldTapped
            | Found::IntoGraveyard
            | Found::OnTopAfterShuffle
            | Found::RevealOnTopAfterShuffle
            | Found::Exile
            | Found::ExileWithThis
            | Found::DifferentNamesExileWithThis
            | Found::Split { .. }
            | Found::SplitMany { .. }
            | Found::Sorted { .. }
            | Found::ByType(_)
            | Found::ExileCounting { .. }
            | Found::ExileFaceDown
            | Found::TappedWithCounters { .. } => return None,
        };
        let cards: Vec<String> = (kinds.iter())
            .map(|&kind| {
                let noun = self.noun(kind, Kind::Card(None));
                with_article(&noun.singular(Kind::Card(None)))
            })
            .collect();
        let cards = list(&cards, "and");
        let whose = self.possessive(player);
        Some(format!(
            "{whose} library for {cards}. {reveal} into {whose} {into}, then shuffle"
        ))
    }
}
