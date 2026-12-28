//! Counts that leave one out: "other spells" for a resolving spell, and "other than the first"
//! or "for each other" for a count less one.

use super::super::Ctx;
use super::super::filters::Kind;
use crate::effect::{Amount, Players};
use crate::filter::Filter;
use crate::{Span, Tally};

/// What a count less one counts.
#[derive(Clone, Copy)]
enum Beyond {
    Spells,
    Entered(&'static Filter),
}

/// `amount` as a count of your spells or entered permanents this turn, less one.
fn beyond_the_first(amount: Amount) -> Option<Beyond> {
    let Amount::Difference(&Amount::Tally(Players::You, tally, Span::ThisTurn), &Amount::Fixed(1)) =
        amount
    else {
        return None;
    };
    match tally {
        Tally::SpellsCast => Some(Beyond::Spells),
        Tally::EnteredMatching(filter) => Some(Beyond::Entered(filter)),
        _ => None,
    }
}

impl Ctx {
    /// "Each spell you've cast this turn other than the first", after "for", or "each other
    /// Zombie that entered the battlefield under your control this turn".
    pub(in crate::render) fn each_beyond_the_first(&mut self, amount: Amount) -> Option<String> {
        Some(match beyond_the_first(amount)? {
            Beyond::Spells => "spell you've cast this turn other than the first".to_owned(),
            Beyond::Entered(filter) => {
                let noun = self
                    .noun(*filter, Kind::Permanent)
                    .singular(Kind::Permanent);
                format!("other {noun} that entered the battlefield under your control this turn")
            }
        })
    }

    /// Counters counted by a count less one, or a multiple of one: how many for each, and what
    /// each is.
    pub(in crate::render) fn counters_beyond_the_first(
        &mut self,
        amount: Amount,
    ) -> Option<(u8, String)> {
        let (n, of) = match amount {
            Amount::Times(n, &of) => (n, of),
            other => (1, other),
        };
        Some((n, self.each_beyond_the_first(of)?))
    }

    /// [`Amount::OTHER_SPELLS_CAST`], with what is added to it first: "2 plus the number of
    /// other spells you've cast this turn". Also [`Amount::OTHER_SPELLS_CAST_MANA_VALUE`].
    pub(in crate::render) fn other_spells(amount: Amount) -> Option<String> {
        const SAID: &str = "the number of other spells you've cast this turn";
        match amount {
            Amount::Plus(n, of) if *of == Amount::OTHER_SPELLS_CAST => {
                Some(format!("{n} plus {SAID}"))
            }
            other if other == Amount::OTHER_SPELLS_CAST => Some(SAID.to_owned()),
            other if other == Amount::OTHER_SPELLS_CAST_MANA_VALUE => {
                Some("the total mana value of other spells you've cast this turn".to_owned())
            }
            _ => None,
        }
    }
}
