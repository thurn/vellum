//! Effects that ask how much damage a source would deal, or whether it shares a color with what the
//! damage would be dealt to: "If a source would deal 3 or less damage to this creature, prevent that
//! damage" ([`Rewrite::PreventAllIfAtMost`]), "If a source would deal 4 or more damage to a permanent
//! or player, that source deals 3 damage to that permanent or player instead" ([`Rewrite::AtMost`])
//! and "Prevent all damage that would be dealt to a creature by another creature if they share a
//! color" ([`Rewrite::PreventAllIfSharesColor`]).
//!
//! Each looks at the damage as it is when the effect would apply, after what applied before it (see
//! CR 616.1). Each token of a stack is a source of its own.
//!
//! Implements: none. The damage module applies what this reads.

use vellum_card::{Colors, Rewrite};
use vellum_kernel::{Number, UnsignedNumber as _};

use super::{Change, Damage, Prevented};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::{Dealers, Recipient};
use crate::state::{ObjectRef, State};
use crate::table::GameTable;

/// Whether `rewrite` is one of the effects that [`change`] reads.
pub(super) fn says(rewrite: Rewrite) -> bool {
    matches!(
        rewrite,
        Rewrite::PreventAllIfAtMost(_) | Rewrite::AtMost(_) | Rewrite::PreventAllIfSharesColor
    )
}

/// What `rewrite` does to the damage `p`, which `counters` divides among the tokens of a stack, or
/// none while it leaves the damage as it is.
pub(super) fn change<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    (p, counters): (&Damage<L>, &Prevented<L>),
    rewrite: Rewrite,
) -> Option<Change> {
    // What the first tokens deal, and the last one, which never deals more.
    let (first, last) = shares(counters.dealing, p.amount);
    if let Rewrite::PreventAllIfAtMost(n) = rewrite {
        if first <= n.into() {
            Some(Change::PreventAll)
        } else {
            (last <= n.into()).then_some(Change::PreventUpTo(n))
        }
    } else if let Rewrite::AtMost(n) = rewrite {
        (first > n.into()).then_some(Change::AtMost(n))
    } else {
        shares_color(s, t, p).then_some(Change::PreventAll)
    }
}

/// Whether the source of `p` is a permanent other than the one that the damage would be dealt to and
/// shares a color with it.
fn shares_color<L: Layout>(s: &State<L>, t: &GameTable, p: &Damage<L>) -> bool {
    let Recipient::Permanent(to) = p.to else {
        return false;
    };
    p.source != to
        && !super::colorless::is_colorless(s, t, p.source)
        && permanent_colors(s, t, p.source).intersects(s.colors(t, to.slot))
}

/// The colors of the permanent `source`, or those it last had where it has left the battlefield or
/// phased out (see CR 608.2h). None for a card in another zone, such as a creature card in a
/// graveyard whose ability deals the damage: "a creature" is a permanent (see CR 109.2).
fn permanent_colors<L: Layout>(s: &State<L>, t: &GameTable, source: ObjectRef<L>) -> Colors {
    let object = s.object(source.slot);
    if s.is_current(source) && object.on_battlefield() && !object.is_phased_out() {
        s.colors(t, source.slot)
    } else {
        (s.last_known(source)).map_or(Colors::NONE, |known| known.derived.colors)
    }
}

/// What the first of the tokens `dealing` deals of the `amount` that they deal together, and the last:
/// all of it for one source.
fn shares<L: Layout>(dealing: Dealers<L>, amount: L::Count) -> (u64, u64) {
    let amount = amount.to_u64();
    let last = dealing.first() + (dealing.tokens() - 1);
    (dealing.each(amount), dealing.share(amount, last))
}

/// The sum of what `left` leaves of what each of the tokens `dealing` deals of `amount`.
fn of_each_share<L: Layout>(
    dealing: Dealers<L>,
    amount: L::Count,
    left: &dyn Fn(u64) -> u64,
) -> Result<L::Count, Full> {
    let (first, last) = shares(dealing, amount);
    (left(first).checked_mul(dealing.tokens() - 1))
        .and_then(|sum| sum.checked_add(left(last)))
        .and_then(<L::Count as Number>::try_from_u64)
        .ok_or_else(Full::here)
}

/// `amount` once each of the tokens `dealing` that would deal more than `n` of it deals `n`.
fn at_most<L: Layout>(dealing: Dealers<L>, amount: L::Count, n: u8) -> Result<L::Count, Full> {
    of_each_share(dealing, amount, &|share| share.min(n.into()))
}

/// `amount` once what each of the tokens `dealing` would deal of it is prevented where that is `n` or
/// less.
fn more_than<L: Layout>(dealing: Dealers<L>, amount: L::Count, n: u8) -> Result<L::Count, Full> {
    of_each_share(dealing, amount, &|share| {
        if share > n.into() { share } else { 0 }
    })
}

impl<L: Layout> Prevented<L> {
    /// [`at_most`], of the tokens that deal the damage being replaced, or its one source.
    pub(super) fn at_most(&self, amount: L::Count, n: u8) -> Result<L::Count, Full> {
        at_most(self.dealing, amount, n)
    }

    /// [`more_than`], of the tokens that deal the damage being replaced, or its one source.
    pub(super) fn more_than(&self, amount: L::Count, n: u8) -> Result<L::Count, Full> {
        more_than(self.dealing, amount, n)
    }
}

#[cfg(test)]
mod tests {
    use super::{at_most, more_than};
    use crate::layout::Large;
    use crate::replacement::event::Dealers;

    /// Three tokens would deal 4 damage each, and a shield took some of what the last ones deal.
    #[test]
    fn each_token_of_a_stack_is_a_source_of_its_own() {
        for (amount, limited, left) in [(12, 9, 12), (11, 9, 8), (9, 7, 8), (4, 3, 4)] {
            let dealing = Dealers::<Large>::dividing(amount, 4, 0);
            assert_eq!(at_most(dealing, amount, 3).unwrap(), limited);
            assert_eq!(more_than(dealing, amount, 3).unwrap(), left);
        }
    }
}
