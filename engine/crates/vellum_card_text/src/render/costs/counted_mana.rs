//! Generic mana payments that depend on a count or another amount.

use crate::Quality;
use std::fmt::Write as _;

use super::{Amount, Ctx, Filter, Kind, Players};
use crate::Ability;
use crate::effect::Objects;
use crate::mana::ManaColor;

impl Ctx {
    /// The sentence after an ability's effect that says what the {X} of its cost is: "X is the mana
    /// value of the exiled card." Or, where the cost has mana of its own and the generic mana is
    /// a number of objects, "This ability costs {1} more to activate for each ...". None once the cost is said as the mana it comes to.
    pub(in crate::render) fn define_cost_x(&mut self, ability: &Ability, text: &mut String) {
        if self.mana_totaled {
            return;
        }
        for &amount in ability.cost().generic_amounts() {
            if matches!(amount, Amount::Count(_)) && !ability.cost().mana.is_zero() {
                let more = self
                    .less_by(amount, "activate")
                    .replacen(" less ", " more ", 1);
                let _ = write!(text, " This ability costs {more}.");
                continue;
            }
            if let Amount::Times(2, &Amount::ManaValue(Objects::Target(_))) = amount {
                text.push_str(" X is twice the mana value of that spell.");
                continue;
            }
            let amount = if let Amount::Times(_, &each) = amount {
                each
            } else {
                amount
            };
            let x = if let Amount::ManaValue(objects) = amount {
                format!("the mana value of {}", self.objects(objects))
            } else {
                self.amount(amount)
            };
            let _ = write!(text, " X is {x}.");
        }
        if (ability.cost().parts().iter()).any(crate::CostPart::chooses_exiled_x) {
            text.push_str(" X is the mana value of that card.");
        }
    }

    /// Whether the ability's cost has an {X} that is the mana value of "the exiled card", which its
    /// text calls one card throughout though it may be several (see CR 607.3).
    pub(in crate::render) fn costs_exiled_card(&self) -> bool {
        self.ability.is_some_and(|ability| {
            (ability.cost().generic_amounts())
                .any(|amount| *amount == Amount::ManaValue(Objects::ExiledWithThis))
        })
    }

    /// "Pay {G} for each wind counter on it": a mana of the colour for each of what `amount`
    /// counts.
    pub(in crate::render) fn mana_for_each(&mut self, color: ManaColor, amount: Amount) -> String {
        let symbol = crate::render::words::symbol(color);
        if amount == Amount::ThatMany
            && let Some(counted) = self.counted
        {
            format!("pay {symbol} for each {}", counted.each())
        } else if let Amount::Counters(objects, kind) = amount {
            let on = self.objects(objects);
            format!("pay {symbol} for each {} counter on {on}", kind.name())
        } else {
            let amount = self.amount(amount);
            format!("pay {symbol} X times, where X is {amount}")
        }
    }

    /// As much generic mana as `amount` says: "{1} for each card in your graveyard", or "{X},
    /// where X is its power".
    pub(in crate::render) fn generic_for(&mut self, amount: Amount) -> String {
        if let Amount::Fixed(n) = amount {
            format!("{{{n}}}")
        } else if amount == Amount::ThatMany
            && let Some(counted) = self.counted
        {
            format!("{{1}} for each {}", counted.each())
        } else if let Amount::Counters(objects, kind) = amount
            && !self.where_x
        {
            // "For each +1/+1 counter on it": the sentence has just named the source.
            let on = if objects == Objects::This {
                "it".to_owned()
            } else {
                self.objects(objects)
            };
            format!("{{1}} for each {} counter on {on}", kind.name())
        } else if let Amount::Count(objects) = amount {
            format!("{{1}} for each {}", self.one_of_counted(*objects))
        } else if let Amount::Counters(Objects::This, kind) = amount
            && !self.where_x
        {
            // Musician: "{1} for each music counter on it".
            format!("{{1}} for each {} counter on it", kind.name())
        } else if let Amount::Times(n, Amount::Count(objects)) = amount {
            format!("{{{n}}} for each {}", self.one_of_counted(**objects))
        } else if let Amount::Times(n, &Amount::Counters(objects, kind)) = amount {
            let on = self.objects(objects);
            format!("{{{n}}} for each {} counter on {on}", kind.name())
        } else if let Amount::Plus(n, &Amount::Count(objects)) = amount {
            let each = self.one_of_counted(*objects);
            format!("{{{n}}} plus an additional {{1}} for each {each}")
        } else if let Amount::Plus(n, &Amount::Party(Players::You)) = amount {
            format!("{{{n}}} plus an additional {{1}} for each creature in your party")
        } else if let Amount::Distinct(Quality::BasicLandType, objects) = amount
            && !self.where_x
        {
            format!(
                "{{1}} for each basic land type among {}",
                self.tallied(*objects)
            )
        } else if let Amount::Greatest(..) = amount
            && !self.where_x
        {
            // Repulsive Mutation's "mana equal to the greatest power among creatures you
            // control": the spell has an X of its own.
            format!("mana equal to {}", self.amount(amount))
        } else {
            let said = self.amount(amount);
            self.said_x = Some(amount);
            format!("{{X}}, where X is {said}")
        }
    }

    /// The additional mana a graveyard casting permission asks for.
    pub(in crate::render) fn graveyard_payment(&mut self, filter: Filter) -> String {
        let kind = Kind::Card(None);
        let card = self.noun(filter, kind).singular(kind);
        format!("pay {{1}} more to cast it for each other {card} in your graveyard")
    }
}
