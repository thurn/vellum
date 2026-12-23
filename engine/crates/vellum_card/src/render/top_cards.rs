//! "The top N cards of a library", of a fixed count, an announced X or an amount said after
//! the library as X.

use super::Ctx;
use super::words::number;
use crate::effect::{Amount, Players};

impl Ctx {
    /// "The top card of your library", "the top four cards of target player's library", "the
    /// top X cards of your library, where X is one plus the mana value of the sacrificed
    /// artifact".
    pub(super) fn top_cards(&mut self, player: Players, count: Amount) -> String {
        // A sum is said after the library, as X: "the top X cards of your library, where X is
        // one plus the mana value of the sacrificed artifact".
        if let Amount::Plus(n, amount) = count {
            let whose = self.possessive(player);
            let amount = if let Amount::ManaValue(objects) = *amount {
                format!("the mana value of {}", self.objects(objects))
            } else {
                self.amount(*amount)
            };
            return format!(
                "the top X cards of {whose} library, where X is {} plus {amount}",
                number(n)
            );
        }
        // "Look at that many cards from the top of your library".
        if let Amount::ThatMany | Amount::Carried = count {
            let whose = self.possessive(player);
            return format!("that many cards from the top of {whose} library");
        }
        let cards = match count {
            Amount::Fixed(1) => "card".to_owned(),
            Amount::Fixed(n) => format!("{} cards", number(n)),
            Amount::X => "X cards".to_owned(),
            other @ (Amount::ThatMany
            | Amount::Carried
            | Amount::ThoseOf(_)
            | Amount::Count(_)
            | Amount::Times(..)
            | Amount::DividedBy { .. }
            | Amount::Half { .. }
            | Amount::Plus(..)
            | Amount::Difference(..)
            | Amount::Greatest(..)
            | Amount::Distinct(..)
            | Amount::Party(_)
            | Amount::Power(_)
            | Amount::Toughness(_)
            | Amount::Devoured(_)
            | Amount::Blockers { .. }
            | Amount::Divided { .. }
            | Amount::PlayersAttacked
            | Amount::UnspentMana(_)
            | Amount::ExcessDamage(_)
            | Amount::GreatestSharingCreatureType(_)
            | Amount::ManaValue(_)
            | Amount::ColorsOf(_)
            | Amount::CreatureTypesOf(_)
            | Amount::AtMost(..)
            | Amount::Counters(..)
            | Amount::AllCounters(_)
            | Amount::PlayerCounters(..)
            | Amount::Life(_)
            | Amount::Most(..)
            | Amount::Fewest(..)
            | Amount::PlayersWho(..)
            | Amount::Devotion { .. }
            | Amount::If { .. }
            | Amount::Speed(_)
            | Amount::StartingLife(_)
            | Amount::Tally(..)
            | Amount::TimesResolvedThisTurn
            | Amount::SpellsCastBefore
            | Amount::TimesReplicated
            | Amount::TimesKicked
            | Amount::ColorsSpent
            | Amount::ManaSpent(_)) => format!("{} cards", self.amount(other)),
        };
        let whose = self.possessive(player);
        format!("the top {cards} of {whose} library")
    }
}
