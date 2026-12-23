//! The abilities an effect gives that no quotation spells out: those of other cards, and
//! flashback.

use super::Ctx;
use super::filters::Kind;
use crate::continuous::FlashbackCost;

impl Ctx {
    /// "All activated abilities of all creature cards exiled with this artifact" or "all
    /// activated abilities of all creature cards in all graveyards" ([`crate::Modification::Lend`]).
    pub(super) fn lent(&mut self, lent: &crate::Lent) -> String {
        let which = match lent.which {
            crate::Lends::Activated => "all activated abilities",
            crate::Lends::ActivatedAndTriggered => "all activated and triggered abilities",
        };
        let kind = Kind::Card(None);
        match lent.from {
            crate::LentFrom::ExiledWithThis(filter) => {
                let cards = self.noun(filter, kind).plural(kind);
                format!("{which} of all {cards} exiled with {}", self.this)
            }
            crate::LentFrom::Graveyards(filter) => {
                let cards = self.noun(filter, kind).plural(kind);
                format!("{which} of all {cards} in all graveyards")
            }
            crate::LentFrom::LastChosen => format!("{which} of the last chosen card"),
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
