//! Taking one ability from a permanent in layer 6, the one that says "This creature loses this
//! ability" ([`vellum_card::Modification::LoseThisAbility`]), whether the permanent prints it or an
//! effect granted or lent it.
//!
//! Implements: CR 113.10b

use vellum_kernel::abilities::ThisAbility;
use vellum_kernel::derive::Rederive;

use crate::bitboard::Bitboard;
use crate::card::FaceAbility;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::{AbilityMask, GrantRow, GrantSource};
use crate::table::{Capability, GameTable};

/// Takes `lost` from each permanent in `members`, for the resolved effect `granter`
/// ([CR 113.10b]): "Effects that remove an ability remove all instances of it." So it takes the
/// ability the permanent prints, and each that an effect before this one granted or lent it. A
/// permanent that does not have the ability now, such as one whose copy effect has ended, loses
/// nothing.
///
/// The row of the table of grants that lends an ability may lend others too, and to other
/// permanents, and a card under a merged permanent has no bits of its own. So another row says
/// that this permanent lost the ability ([`GrantRow::loss`]), which its abilities are read with.
///
/// [CR 113.10b]: https://yawgatog.com/resources/magic-rules/#R11310b
#[cold]
#[inline(never)]
pub(super) fn lose<L: Layout>(
    s: &mut Rederive<'_, L>,
    t: &GameTable,
    members: Bitboard<L::Slot>,
    lost: ThisAbility<L>,
    granter: Option<GrantSource<L>>,
) -> Result<(), Full> {
    let mut loss = None;
    super::for_each_member(s, members, |s, i| {
        let slot = s.battlefield()[i];
        if let FaceAbility::Own(index) = lost.ability
            && s.definition(slot).record(t) == (lost.card, lost.face)
        {
            let d = &mut s.results()[i];
            d.lost = d.lost.with(index).ok_or(Full::here())?;
        }
        let mut granted = s.rows()[i].granted;
        let mut apart = t.can(Capability::Merges);
        for (k, &row) in s.grant_rows().iter().enumerate() {
            if !granted.has_row(k) {
                continue;
            }
            apart |= row.is_lent();
            if lost.is_granted_by(t, row) {
                granted = granted.without_row(k);
            }
        }
        if apart {
            let k = match loss {
                Some(k) => k,
                None => {
                    let source = granter.expect("a resolved effect takes the ability");
                    *loss.insert(s.add_grant(GrantRow::loss(lost.card, source))?)
                }
            };
            granted = granted.with_row(k).ok_or(Full::here())?;
        }
        s.results()[i].granted = granted;
        Ok(())
    })
}
