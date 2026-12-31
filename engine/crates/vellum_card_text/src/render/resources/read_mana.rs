//! Mana whose kinds an ability reads from other objects, in words.

use super::super::Ctx;
use crate::cost::{CostAction, CostPart};
use crate::effect::Amount;
use crate::filter::Filter;
use crate::mana::Term;

impl Ctx {
    /// "One mana of any type that a land you control could produce", or "of any color".
    pub(super) fn mana_others_could_produce(
        &mut self,
        count: &str,
        kind_of: &str,
        filter: Filter,
    ) -> String {
        let kind = super::super::filters::Kind::Permanent;
        let what = self.noun(filter, kind).indefinite(kind);
        format!("{count} mana of any {kind_of} that {what} could produce")
    }

    /// "One mana of any type the sacrificed land could produce", named as the ability's cost
    /// names what it sacrifices or untaps.
    pub(super) fn mana_paid_could_produce(&mut self, count: &str) -> String {
        let sacrificed = self.ability.and_then(|ability| {
            ability.cost().parts().iter().find_map(|part| match part {
                CostPart::Chosen(CostAction::Sacrifice, chosen) => Some(chosen.filter),
                _ => None,
            })
        });
        let kind = super::super::filters::Kind::Permanent;
        // "Untap a tapped land an opponent controls: Add one mana of any type that land could
        // produce."
        if let Some(untapped) = (self.ability).and_then(|ability| ability.cost().chosen_untap()) {
            let noun = self.noun(untapped.filter, kind).singular(kind);
            let noun = noun.split(" an opponent").next().unwrap_or_default();
            return format!("{count} mana of any type that {noun} could produce");
        }
        let what = sacrificed.map_or_else(
            || "permanent".to_owned(),
            |filter| self.noun(filter, kind).singular(kind),
        );
        format!("{count} mana of any type the sacrificed {what} could produce")
    }

    /// "One mana of any color among legendary permanents you control".
    pub(super) fn mana_among_permanents(&mut self, count: &str, filter: Filter) -> String {
        let kind = super::super::filters::Kind::Permanent;
        let permanents = self.noun(filter, kind).plural(kind);
        format!("{count} mana of any color among {permanents}")
    }

    /// "One mana of any color among legendary creature cards in your graveyard".
    pub(super) fn mana_among_graveyard(&mut self, count: &str, filter: Filter) -> String {
        let kind = super::super::filters::Kind::Card(None);
        let cards = self.noun(filter, kind).plural(kind);
        format!("{count} mana of any color among {cards} in your graveyard")
    }
}

/// How many mana "add ... mana of that type instead" adds, for a product of one type read from
/// other permanents ([`Term::could_produce_uniform`]).
pub(super) fn more_of_that_type(terms: &[Term]) -> Option<u8> {
    let [
        Term {
            kinds: crate::mana::Kinds::CouldProduce(_),
            amount:
                Amount::If {
                    then: &Amount::Fixed(n),
                    ..
                },
            uniform: true,
        },
    ] = *terms
    else {
        return None;
    };
    Some(n)
}
