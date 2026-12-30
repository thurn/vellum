//! Templates for the keyword effects that move or read particular cards.

use super::Ctx;
use crate::Filter;
use crate::effect::{Objects, Players};

impl Ctx {
    /// "Recruit", or "you recruit" where the card records that it says "you" (The Queen of Dale),
    /// with the reminder text that every card with it prints.
    pub(super) fn recruit(&mut self, player: Players) -> String {
        let clause = self.clause(player, ("recruit", "recruits"), |_| String::new());
        if player != Players::You {
            return clause;
        }
        format!(
            "{clause}. (Draw a card, then discard a card. If you discarded a nonland card, create \
             a 1/1 white Human Soldier creature token.)"
        )
    }

    /// "Remove all but one +1/+1 counter from ~" ([`KeywordEffect::RemoveAllBut`]).
    pub(super) fn remove_all_but(&mut self, kind: crate::counter::CounterKind, keep: u8) -> String {
        let count = if keep == 1 {
            "one".to_owned()
        } else {
            keep.to_string()
        };
        let counters = if keep == 1 { "counter" } else { "counters" };
        let rest = format!(
            "all but {count} {} {counters} from {}",
            kind.name(),
            self.this.clone()
        );
        self.clause(Players::You, ("remove", "removes"), |_| rest.clone())
    }

    pub(super) fn collect_evidence_x(&mut self, player: Players) -> String {
        // What "when you do" carries is the X.
        self.paid_x = true;
        let who = if player == Players::You {
            "you".to_owned()
        } else {
            self.player(player)
        };
        format!("{who} may collect evidence X")
    }

    pub(super) fn exile_and_collect_evidence(&mut self, card: Objects, n: u8) -> String {
        let card = self.objects(card);
        format!("you may exile {card} and collect evidence {n}")
    }

    /// "That player discards all nonland cards with the same name as another card in their hand."
    pub(super) fn discard_sharing_names(&mut self, player: Players, filter: Filter) -> String {
        let who = self.player(player);
        let kind = if filter == Filter::Not(&Filter::Types(crate::Types::LAND)) {
            "nonland "
        } else {
            ""
        };
        format!("{who} discards all {kind}cards with the same name as another card in their hand")
    }

    /// Charmed Pendant's "For each colored mana symbol in the milled card's mana cost, add one
    /// mana of that color."
    pub(super) fn milled_symbols(&mut self, player: Players) -> String {
        let adds = if player == Players::You {
            "add".to_owned()
        } else {
            format!("{} adds", self.player(player))
        };
        format!(
            "for each colored mana symbol in the milled card's mana cost, {adds} one mana of that \
             color"
        )
    }
}
