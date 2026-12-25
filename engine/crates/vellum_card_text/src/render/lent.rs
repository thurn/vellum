//! The abilities an effect gives that no quotation spells out: those of other cards, and
//! flashback.

use super::Ctx;
use super::filters::{Kind, Noun};
use crate::continuous::FlashbackCost;
use crate::{Filter, Objects, Zone};

impl Ctx {
    /// "All activated abilities of all creature cards exiled with this artifact" or "all
    /// activated abilities of all creature cards in all graveyards" ([`crate::Modification::Lend`]).
    pub(super) fn lent(&mut self, lent: &crate::Lent) -> String {
        // "Each activated ability of the exiled cards used to craft it. You may activate each of
        // those abilities only once each turn."
        if lent.which.once_each_turn() {
            let abilities = match lent.from {
                crate::LentFrom::ExiledWithThis(Filter::Any) => {
                    format!("each activated ability of {}", self.exiled_with_this("it"))
                }
                crate::LentFrom::ExiledWithThis(_)
                | crate::LentFrom::Graveyards(_)
                | crate::LentFrom::Battlefield(_)
                | crate::LentFrom::LastChosen => self.lent(&crate::Lent {
                    which: crate::Lends::Activated,
                    ..*lent
                }),
            };
            return format!(
                "{abilities}. You may activate each of those abilities only once each turn"
            );
        }
        let which = match lent.which {
            crate::Lends::Activated
            | crate::Lends::ActivatedNonMana
            | crate::Lends::ActivatedOnceEachTurn => "all activated abilities",
            crate::Lends::ActivatedAndTriggered => "all activated and triggered abilities",
        };
        let kind = Kind::Card(None);
        let from = match lent.from {
            crate::LentFrom::ExiledWithThis(filter) => {
                let cards = self.noun(filter, kind).plural(kind);
                format!("{which} of all {cards} exiled with {}", self.this)
            }
            crate::LentFrom::Graveyards(filter) => {
                let cards = self.noun(filter, kind).plural(kind);
                format!("{which} of all {cards} in all graveyards")
            }
            // "Creatures you control that don't have the same name as this creature."
            crate::LentFrom::Battlefield(filter) => {
                let permanents = self.permanents_but_its_namesakes(filter);
                format!("{which} of {permanents}")
            }
            crate::LentFrom::LastChosen => format!("{which} of the last chosen card"),
        };
        if lent.which.mana() {
            from
        } else {
            format!("{from} except mana abilities")
        }
    }
}

impl Ctx {
    /// The permanents a filter accepts, with a part that leaves out those named as the permanent
    /// with the ability said last: "creatures you control that don't have the same name as this
    /// creature".
    fn permanents_but_its_namesakes(&mut self, filter: Filter) -> String {
        const NAMESAKE: Filter = Filter::Not(&Filter::SameNameAs(&Objects::This));
        let kind = Kind::of_zone(Zone::Battlefield);
        let Filter::All(parts) = filter else {
            return self.noun(filter, kind).plural(kind);
        };
        let mut noun = Noun::default();
        for &part in parts.iter().filter(|&&part| part != NAMESAKE) {
            self.add(&mut noun, part, kind);
        }
        let permanents = noun.plural(kind);
        if parts.contains(&NAMESAKE) {
            format!(
                "{permanents} that don't have the same name as {}",
                self.this
            )
        } else {
            permanents
        }
    }
}

/// "Flashback. The flashback cost is equal to that card's mana cost" or "flashback {1}", as
/// Iroh, Grand Lotus says both.
pub(super) fn flashback(cost: FlashbackCost) -> String {
    match cost {
        FlashbackCost::ItsManaCost => {
            "flashback. The flashback cost is equal to that card's mana cost".to_owned()
        }
        FlashbackCost::Generic(n) => format!("flashback {{{n}}}"),
    }
}
