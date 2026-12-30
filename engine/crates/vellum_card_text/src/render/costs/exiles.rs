//! An exile of the permanent a cost is on, said together with others it takes; the reveal of the
//! card a cost is on, and its return to a hand or a library; and the cards opponents own that a cost puts from exile into their
//! graveyards.

use super::{Chosen, CostAction, CostPart, Ctx, Filter, Kind, Measure, Zone, number};

/// "Exile the top ten cards of your library" ([`CostPart::ExileTop`]).
pub(super) fn top(n: u8) -> String {
    if n == 1 {
        "exile the top card of your library".to_owned()
    } else {
        format!("exile the top {} cards of your library", number(n))
    }
}

impl Ctx {
    /// "Exile the top three black cards of your graveyard" ([`CostPart::ExileTopOfGraveyard`]).
    pub(super) fn graveyard_top(&mut self, count: u8, filter: crate::Filter) -> String {
        let card = Kind::Card(None);
        let noun = self.noun(filter, card);
        if count == 1 {
            format!("exile the top {} of your graveyard", noun.singular(card))
        } else {
            let cards = noun.plural(card);
            format!("exile the top {} {cards} of your graveyard", number(count))
        }
    }

    /// "Exile this Vehicle and four other artifact creatures and/or Vehicles you control": the
    /// permanent and several others leave the battlefield, which the text says with one verb.
    /// Or a card is exiled and its mana cost paid, which "and" joins. `actions` are the two parts of `parts` as each reads alone.
    pub(super) fn this_and_others_exiled(
        &mut self,
        parts: &[CostPart],
        actions: &[String],
    ) -> Option<String> {
        // "Exile a creature card from your graveyard and pay its mana cost".
        if let ([.., CostPart::PaidCardManaCost], [exile, pay]) = (parts, actions) {
            return Some(format!("{exile} and {pay}"));
        }
        let [
            CostPart::This(CostAction::Exile),
            CostPart::Chosen(CostAction::Exile, others),
        ] = parts
        else {
            return None;
        };
        let Measure::Count(n @ 2..) = others.measure else {
            return None;
        };
        if !others.other
            || others.zone != Zone::Battlefield
            || super::super::references::mentions_owner(others.filter)
        {
            return None;
        }
        let [this, _] = actions else {
            return None;
        };
        let kind = Kind::Permanent;
        let things = self.noun(others.filter, kind).some_of_each(kind);
        Some(format!(
            "{this} and {} other {things} you control",
            number(n)
        ))
    }

    /// "Return this land to its owner's hand".
    pub(super) fn this_returned(&self) -> String {
        format!("return {} to its owner's hand", self.this)
    }

    /// "Put this creature on the bottom of its owner's library", or for an ability that works only
    /// in a graveyard "put this card from your graveyard on the bottom of your library".
    pub(super) fn this_bottomed(&self) -> String {
        if self
            .ability
            .is_some_and(|a| a.zones() == crate::ZoneSet::GRAVEYARD)
        {
            return "put this card from your graveyard on the bottom of your library".to_owned();
        }
        format!("put {} on the bottom of its owner's library", self.this)
    }

    /// "Put a card exiled with this creature into its owner's graveyard", or "a creature card".
    pub(super) fn exiled_with_this_put(&mut self, filter: Filter) -> String {
        let kind = Kind::Card(None);
        let card = self.noun(filter, kind).indefinite(kind);
        format!(
            "put {card} exiled with {} into its owner's graveyard",
            self.this
        )
    }

    /// "Reveal this card", with "from your hand" for an ability that works only there.
    pub(super) fn this_revealed(&self) -> String {
        if self
            .ability
            .is_some_and(|a| a.zones() == crate::ZoneSet::HAND)
        {
            "reveal this card from your hand".to_owned()
        } else {
            "reveal this card".to_owned()
        }
    }
}

/// "collect evidence 3" (CR 701.59a), where `part` collects evidence.
pub(super) fn evidence_words(part: CostPart) -> Option<String> {
    if part.is_evidence_of_targets() {
        return Some(
            "collect evidence X, where X is the total mana value of the permanents this spell \
             targets"
                .to_owned(),
        );
    }
    part.evidence().map(|n| format!("collect evidence {n}"))
}

/// "put a card an opponent owns from exile into that player's graveyard", or for several "put two
/// cards your opponents own from exile into their owners' graveyards".
pub(super) fn process(chosen: Chosen) -> Option<String> {
    let Measure::Count(n) = chosen.measure else {
        return None;
    };
    Some(format!("put {}", processed(n)))
}

/// "a card an opponent owns from exile into that player's graveyard", or for `n` of 2 or more "two
/// cards your opponents own from exile into their owners' graveyards": what is put where.
pub(in crate::render) fn processed(n: u8) -> String {
    if n == 1 {
        return "a card an opponent owns from exile into that player's graveyard".to_owned();
    }
    format!(
        "{} cards your opponents own from exile into their owners' graveyards",
        number(n)
    )
}
