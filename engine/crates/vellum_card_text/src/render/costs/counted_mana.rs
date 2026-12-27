//! Generic mana payments that depend on a count or another amount.

use super::{Amount, Ctx, Filter, Kind, Players};

impl Ctx {
    /// As much generic mana as `amount` says: "{1} for each card in your graveyard", or "{X},
    /// where X is its power".
    pub(in crate::render) fn generic_for(&mut self, amount: Amount) -> String {
        if let Amount::Count(objects) = amount {
            format!("{{1}} for each {}", self.one_of_counted(*objects))
        } else if let Amount::Times(n, Amount::Count(objects)) = amount {
            format!("{{{n}}} for each {}", self.one_of_counted(**objects))
        } else if let Amount::Plus(n, &Amount::Count(objects)) = amount {
            let each = self.one_of_counted(*objects);
            format!("{{{n}}} plus an additional {{1}} for each {each}")
        } else if let Amount::Plus(n, &Amount::Party(Players::You)) = amount {
            format!("{{{n}}} plus an additional {{1}} for each creature in your party")
        } else if let Amount::Greatest(..) = amount
            && !self.where_x
        {
            // Repulsive Mutation's "mana equal to the greatest power among creatures you
            // control": the spell has an X of its own.
            format!("mana equal to {}", self.amount(amount))
        } else {
            format!("{{X}}, where X is {}", self.amount(amount))
        }
    }

    /// The additional mana a graveyard casting permission asks for.
    pub(in crate::render) fn graveyard_payment(&mut self, filter: Filter) -> String {
        let kind = Kind::Card(None);
        let card = self.noun(filter, kind).singular(kind);
        format!("pay {{1}} more to cast it for each other {card} in your graveyard")
    }
}
