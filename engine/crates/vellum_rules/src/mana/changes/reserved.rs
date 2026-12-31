//! Restricted mana that a triggered mana ability adds to a tap only while the player pays a cost that
//! it may pay ([`ManaChange::MayAddRestricted`]): "Whenever an Island is tapped for mana, its
//! controller may add an additional {U}. ... Spend this mana only to pay cumulative upkeep costs."
//!
//! Implements: none. `mana::changes` declares the rules of CR 106.12 and CR 605.

use vellum_card::{ManaChange, ManaColor, ManaSet, Words};
use vellum_kernel::mana_memory::{RememberedMana, RestrictionId};

use super::{ActiveChange, MatchingChanges, active};
use crate::filter::Evaluate as _;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::mana::KINDS;
use crate::mana::remembered::{self, Paying};
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::GameTable;

/// What one such ability adds to a tap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::mana) struct Reserved<S> {
    /// The permanent with the ability.
    source: S,
    mana: ManaSet,
    restriction: RestrictionId,
    words: Words,
}

impl<S> MatchingChanges<S> {
    /// How much restricted mana of each kind is added.
    pub(in crate::mana) fn reserved_kinds(&self) -> Result<[u8; KINDS], Full> {
        let mut kinds = [0u8; KINDS];
        for one in &self.reserved {
            let n = &mut kinds[one.mana.colors.trailing_zeros() as usize];
            *n = n.checked_add(one.mana.amount).ok_or(Full::here())?;
        }
        Ok(kinds)
    }
}

impl<L: Layout> ActiveChange<L> {
    /// What the ability adds as the permanent in `slot`, which it accepts, is tapped for mana.
    pub(super) fn reserved(
        &self,
        s: &State<L>,
        t: &GameTable,
        slot: L::Slot,
    ) -> Option<Reserved<L::Slot>> {
        let ManaChange::MayAddRestricted {
            added,
            instead,
            spend,
            ..
        } = self.change
        else {
            return None;
        };
        let source = self.source?;
        let words = s.words_of(source);
        let mana = instead
            .filter(|(filter, _)| filter.matches(s, t, slot, self.controller, &words))
            .map_or(*added, |(_, more)| more);
        let mana = ManaSet {
            colors: super::recolored_kinds(s, t, self.controller, mana.colors),
            ..mana
        };
        Some(Reserved {
            source,
            mana,
            restriction: t.restriction_id(spend)?,
            words,
        })
    }
}

/// The restricted mana that is added to a tap of the permanent in `slot` while `paying` is paid.
#[cold]
#[inline(never)]
pub(in crate::mana) fn reserved_for<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    paying: &Paying<L>,
) -> Result<Vec<Reserved<L::Slot>>, Full> {
    if !paying.reads_restrictions(t) {
        return Ok(Vec::new());
    }
    let tapped = (s.controller(slot), slot);
    Ok(super::apply(s, t, tapped, || active(s, t, Some(paying)))?.reserved)
}

impl<S: crate::ids::SlotId> Reserved<S> {
    /// Adds the mana to `player`'s pool, each unit remembering what it may be spent on, and tells
    /// the abilities that trigger on a mana ability resolving.
    pub(in crate::mana) fn add<L: Layout<Slot = S>>(
        self,
        s: &mut State<L>,
        t: &GameTable,
        sink: &mut Sink<L>,
        player: Seat,
    ) -> Result<(), Full> {
        let source = s.object_ref(self.source);
        let color = ManaColor::ALL[self.mana.colors.trailing_zeros() as usize];
        let mana = RememberedMana {
            color,
            restriction: self.restriction,
            chosen_type: RememberedMana::<L>::NO_TYPE,
            marks: 0,
            source: s.definition(self.source).record(t).0,
            maker: None,
            words: remembered::kept_words(s, &self.words)?,
        };
        let amount = u64::from(self.mana.amount);
        remembered::add_units(s, sink, source, player, mana, amount)?;
        if crate::mana::resolved::heard(t) {
            crate::stack::trigger::mana_ability_resolved(s, t, source, amount)?;
        }
        Ok(())
    }
}
