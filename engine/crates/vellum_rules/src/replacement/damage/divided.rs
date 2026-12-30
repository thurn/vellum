//! How the damage that a stack of tokens deals together divides among them, as effects change it.
//!
//! Implements: none. The damage module applies the effects.

use vellum_kernel::stacks::TokenMultiplicity as _;
use vellum_kernel::{Number, UnsignedNumber as _};

use super::{Change, Damage, Prevented};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::Dealers;

impl<L: Layout> Prevented<L> {
    /// What the first of the tokens that deal `amount` together deals of it: all of it for one
    /// source.
    pub(super) fn of_one(&self, amount: L::Count) -> Result<L::Count, Full> {
        let amount = amount.to_u64();
        let one = self.dealing.each(amount).min(amount);
        <L::Count as Number>::try_from_u64(one).ok_or_else(Full::here)
    }

    /// Notes which tokens of a stack still deal the damage `p`, and how much each, once `change` made
    /// it `p.amount` of the amount `before`. A shield, a redirection or an effect about one token
    /// takes the damage of the first tokens and leaves the others theirs, and any other change is
    /// made to what each of them deals.
    #[inline]
    pub(super) fn redivide(&mut self, change: Change, before: L::Count, p: &mut Damage<L>) {
        if L::Multiplicity::SUPPORTED && self.sources() > 1 {
            self.dealing = divided(self.dealing, change, before.to_u64(), p.amount.to_u64());
            p.dealers = self.dealing;
        }
    }
}

/// The tokens `dealing`, which dealt `before` together, once `change` made that `left`.
fn divided<L: Layout>(dealing: Dealers<L>, change: Change, before: u64, left: u64) -> Dealers<L> {
    if left == before || left == 0 {
        return dealing;
    }
    let had = dealing.each(before);
    let even = left.div_ceil(dealing.tokens());
    let each = if matches!(
        change,
        Change::PreventNextTime
            | Change::PreventSome
            | Change::PreventLinked
            | Change::RedirectNext
            | Change::AlsoDealt
            | Change::DestroyInstead
            | Change::PreventUpTo(_)
    ) {
        had
    } else if let Change::PreventEach(n)
    | Change::MayPreventEach(n)
    | Change::PreventOfSource(n)
    | Change::Less(n) = change
    {
        had.saturating_sub(n.into())
    } else if let Change::PreventAllBut(n) | Change::AtMost(n) = change {
        had.min(n.into())
    } else if let Change::Multiply(n) | Change::MultiplyNext(n) = change {
        had.saturating_mul(n.into())
    } else if let Change::Plus(n) = change {
        had.saturating_add(n.into())
    } else {
        even
    };
    // No more tokens deal it than did before.
    Dealers::dividing(left, each.max(even), dealing.first())
}

#[cfg(test)]
mod tests {
    use super::{Change, divided};
    use crate::layout::Large;
    use crate::replacement::event::Dealers;

    /// What each of three 2/2 tokens deals after each of `changes`, which leaves so much damage.
    fn shares(changes: &[(Change, u64)]) -> [u64; 3] {
        let mut dealing = Dealers::<Large>::of(3, 2);
        let mut amount = 6;
        for &(change, left) in changes {
            dealing = divided(dealing, change, amount, left);
            amount = left;
        }
        [0, 1, 2].map(|place| dealing.share(amount, place))
    }

    #[test]
    fn a_shield_takes_the_damage_of_one_token_after_another() {
        assert_eq!(shares(&[(Change::PreventSome, 5)]), [2, 2, 1]);
        assert_eq!(shares(&[(Change::PreventSome, 2)]), [2, 0, 0]);
    }

    #[test]
    fn a_change_to_what_each_source_deals_keeps_the_division() {
        let (shield, double) = (Change::PreventSome, Change::Multiply(2));
        assert_eq!(shares(&[(shield, 5), (double, 10)]), [4, 4, 2]);
        assert_eq!(shares(&[(double, 12), (shield, 7)]), [4, 3, 0]);
        assert_eq!(shares(&[(shield, 3), (Change::Plus(1), 5)]), [3, 2, 0]);
    }
}
