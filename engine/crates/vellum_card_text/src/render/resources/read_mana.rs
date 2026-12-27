//! Mana whose kinds an ability reads from other objects, in words.

use super::super::Ctx;
use crate::effect::Amount;
use crate::filter::Filter;
use crate::mana::Term;

impl Ctx {
    /// "One mana of any {kind_of} that a land you control could produce", or "of any color".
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
