//! What the card table refuses of abilities and protection an effect takes from other cards.

use super::super::{Checked, Malformed, Scope};
use crate::effect::Objects;

impl Scope<'_> {
    /// Checks the cards that a static ability borrows keywords or protections from.
    pub(super) const fn borrowed_from(&self, from: &crate::LentFrom) -> Result<(), Malformed> {
        match from {
            crate::LentFrom::ExiledWithThis(filter)
            | crate::LentFrom::Graveyards(filter)
            | crate::LentFrom::Exile(filter) => self.filter(filter),
            crate::LentFrom::ChosenPermanent | crate::LentFrom::Battlefield(_) => Err(
                Malformed::NotYet("keywords borrowed from permanents on the battlefield"),
            ),
            // The layers keep what they borrow, and no change of a library makes them apply again.
            crate::LentFrom::LibraryTop(_) => Err(Malformed::NotYet(
                "keywords borrowed from the top card of a library",
            )),
            crate::LentFrom::DelvePayment => Err(Malformed::NotYet(
                "protection borrowed from the cards delve exiled",
            )),
            crate::LentFrom::RemovedFromDraft(_) => Err(Malformed::NotYet(
                "protection borrowed from the cards removed from a draft",
            )),
            crate::LentFrom::Carried => Err(Malformed::Carried),
            crate::LentFrom::Target(_) => Err(Malformed::NotYet("keywords borrowed from a target")),
            crate::LentFrom::LastChosen => Ok(()),
        }
    }

    /// Checks the cards, or the permanents, that a static ability borrows `keywords` from. The layers
    /// don't look for the landwalks of permanents that no keyword names.
    pub(super) const fn keywords_borrowed_from(
        &self,
        keywords: crate::Keywords,
        from: &crate::LentFrom,
    ) -> Result<(), Malformed> {
        match from {
            crate::LentFrom::Battlefield(_)
                if keywords.0 & crate::Keywords::ANY_LANDWALK.0 != 0 =>
            {
                Err(Malformed::NotYet(
                    "landwalk that a static ability borrows from permanents",
                ))
            }
            crate::LentFrom::RemovedFromDraft(_) => Ok(()),
            crate::LentFrom::Battlefield(filter) => self.filter(filter),
            crate::LentFrom::ExiledWithThis(_)
            | crate::LentFrom::Graveyards(_)
            | crate::LentFrom::Exile(_)
            | crate::LentFrom::LastChosen
            | crate::LentFrom::LibraryTop(_)
            | crate::LentFrom::ChosenPermanent
            | crate::LentFrom::DelvePayment
            | crate::LentFrom::Target(_)
            | crate::LentFrom::Carried => self.borrowed_from(from),
        }
    }

    /// Checks the permanents that a static ability borrows protection from any color from.
    pub(super) const fn colors_borrowed_from(
        &self,
        from: &crate::LentFrom,
    ) -> Result<(), Malformed> {
        if let crate::LentFrom::Battlefield(filter) = from {
            self.filter(filter)
        } else {
            Err(Malformed::NotYet(
                "protection from any color borrowed from anything but permanents",
            ))
        }
    }

    /// Checks what a resolving effect borrows as it begins: some `keywords`, or protections, of
    /// permanents, or `keywords` but no landwalk of cards in graveyards. The mana abilities of
    /// basic land types are no keyword that one has.
    pub(super) const fn borrowed_at_once(
        self,
        keywords: Option<crate::Keywords>,
        from: &crate::LentFrom,
    ) -> Checked {
        if let Some(keywords) = keywords
            && (keywords.is_empty() || keywords.0 & crate::Keywords::INTRINSIC_MANA.0 != 0)
        {
            return Err(Malformed::LostKeywords);
        }
        match from {
            crate::LentFrom::Battlefield(filter) => self.filter(filter),
            crate::LentFrom::Graveyards(filter)
                if matches!(keywords, Some(keywords)
                    if keywords.0 & crate::Keywords::ANY_LANDWALK.0 == 0) =>
            {
                self.filter(filter)
            }
            crate::LentFrom::ExiledWithThis(_)
            | crate::LentFrom::Graveyards(_)
            | crate::LentFrom::Exile(_)
            | crate::LentFrom::LastChosen
            | crate::LentFrom::LibraryTop(_)
            | crate::LentFrom::ChosenPermanent
            | crate::LentFrom::DelvePayment
            | crate::LentFrom::RemovedFromDraft(_)
            | crate::LentFrom::Target(_)
            | crate::LentFrom::Carried => Err(Malformed::NotYet(
                "keywords that a resolving effect borrows from cards",
            )),
        }
    }

    /// Checks what a resolving effect lends: the activated abilities of the card whose casting
    /// the ability triggered on, to its own permanent, or of a permanent it targeted, to its own
    /// permanent or to each one on the battlefield that a filter accepts.
    pub(super) const fn resolved_loan(self, objects: &Objects, lent: &crate::Lent) -> Checked {
        if let crate::LentFrom::Target(spec) = lent.from
            && matches!(
                objects,
                Objects::This
                    | Objects::All {
                        zone: crate::Zone::Battlefield,
                        ..
                    }
            )
            && matches!(
                lent.which,
                crate::Lends::Activated | crate::Lends::ActivatedColorAsAny(_)
            )
        {
            return self.objects(&Objects::Target(spec));
        }
        match self.ability.trigger() {
            Some(trigger)
                if matches!(
                    (objects, lent.from),
                    (Objects::This, crate::LentFrom::Carried)
                ) && !lent.which.triggered()
                    && matches!(trigger.subject, crate::Subject::Carried(_))
                    && matches!(trigger.event, crate::TriggerEvent::PlaysFrom { .. }) =>
            {
                Ok(())
            }
            _ => Err(Malformed::NotYet(
                "a resolving effect that lends other abilities than the activated ones of a card cast or a target",
            )),
        }
    }
}

/// Whether an object has the creature types of `of`: only of the last creature card exiled with it
/// so far ([`crate::Modification::CopyCreatureTypesFrom`]).
pub(super) const fn creature_types(of: &crate::Objects) -> super::Checked {
    if matches!(of, crate::Objects::LastExiledCreatureWithThis) {
        Ok(())
    } else {
        Err(super::Malformed::NotYet(
            "the creature types of anything but the last creature card exiled with this",
        ))
    }
}

/// Checks the objects whose ability stickers a static ability gives the abilities of
/// ([`crate::Modification::StickerAbilities`]). Who owns an object and what this permanent is
/// attached to are the same whichever layer applies, so the layers may read them as layer 6 does.
pub(super) const fn stickered(on: &Objects) -> Result<(), Malformed> {
    if let Objects::Other(on) = on {
        stickered(on)
    } else if let Objects::And(one, other) = on {
        match stickered(one) {
            Ok(()) => stickered(other),
            malformed => malformed,
        }
    } else if matches!(
        on,
        Objects::This
            | Objects::All {
                zone: crate::Zone::Battlefield | crate::Zone::Graveyard,
                filter: crate::Filter::Owned(crate::Players::You),
            }
    ) {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "ability stickers on anything but this permanent and the permanents or the cards in a graveyard that you own",
        ))
    }
}
