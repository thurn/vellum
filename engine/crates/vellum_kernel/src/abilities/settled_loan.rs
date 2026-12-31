//! The activated abilities a permanent has at one moment, which an effect that lends "all
//! activated abilities of target creature" ([`vellum_card::LentFrom::Target`]) settles on as it
//! begins.
//!
//! Implements: none. Names the abilities the effect keeps.

use vellum_card::{BasicLandTypes, Keywords, Lends, ObjectAbility};

use super::lent::gives;
use crate::effects::LentOne;
use crate::layout::Layout;
use crate::object::{AbilityMask, GrantRow, GrantSource, ObjectRef};
use crate::state::State;
use crate::table::GameTable;

/// The card that prints an ability, and which one it is.
pub type PrintedAbility<L> = (<L as Layout>::Card, LentOne<L>);

impl<L: Layout> State<L> {
    /// The activated abilities the permanent in `slot` has now, with those other effects gave it
    /// and without those it lost: each that a card prints, in the order of [`State::abilities`],
    /// then the mana abilities of its basic land types, which no card prints (see CR 305.6), as
    /// the keywords that stand for them.
    #[cold]
    #[inline(never)]
    pub fn activated_now(
        &self,
        t: &GameTable,
        slot: L::Slot,
    ) -> (Vec<PrintedAbility<L>>, Keywords) {
        let printed = (self.abilities(t, slot))
            .filter(|&(_, a)| gives(Lends::Activated, false, a))
            .filter_map(|(ability, a)| {
                let (card, face, printed, _) = if let ObjectAbility::Lent(..) = ability {
                    self.lent_ability(t, slot, ability)?
                } else {
                    self.printed_identity(t, slot, ability, a)?
                };
                let one = LentOne {
                    face,
                    ability: printed,
                    granter: self.granter_of(t, slot, ability),
                };
                Some((card, one))
            })
            .collect();
        let row = self.derived(slot);
        let own = if { row.lost } == <L::AbilityMask as AbilityMask>::ALL {
            0
        } else {
            crate::table::land_mana(self.definition(slot).face(t), &self.words_of(slot))
        };
        let kinds = own | { row.keywords }.intrinsic_mana();
        (printed, BasicLandTypes(kinds).mana())
    }

    /// The permanent whose static ability gave the object in `slot` its ability `ability`, or gave
    /// it to the permanent that lends it, while it is on the battlefield.
    #[cold]
    #[inline(never)]
    pub fn granter_of(
        &self,
        t: &GameTable,
        slot: L::Slot,
        ability: ObjectAbility,
    ) -> Option<ObjectRef<L>> {
        let of_row = |row: GrantRow<L>| match row.source {
            GrantSource::Permanent(granter) => Some(self.object_ref(granter)),
            GrantSource::Effect(_) | GrantSource::Counter | GrantSource::Sticker(_) => None,
        };
        match ability {
            ObjectAbility::Granted(k) => of_row(self.granted_row(slot, k)?.1),
            ObjectAbility::Lent(row, k) => {
                let (donor, has, settled) = self.read_lent(t, usize::from(row), k, |loan| {
                    (loan.donor, loan.has, loan.granter)
                })?;
                if let Some(ObjectAbility::Granted(k)) = has {
                    of_row(self.granted_row(donor, k)?.1)
                } else {
                    settled.filter(|&granter| self.is_current(granter))
                }
            }
            // An effect that gives a card an ability names no permanent as its granter.
            ObjectAbility::Own(_) | ObjectAbility::Merged(..) | ObjectAbility::CardGrant(_) => None,
        }
    }
}
