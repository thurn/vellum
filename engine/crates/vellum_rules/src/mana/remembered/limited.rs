//! A cost that only mana from permanents of one subtype or card type pays, as "You may pay {R}{G}
//! rather than pay this spell's mana cost. Spend only mana produced by Treasures to cast it this
//! way" does (`CastingOption::AlternativeFrom`), and "Spend only mana produced by creatures to cast
//! this spell" (`Ability::spend_only_mana_from`, see [CR 106.3]): "If mana is produced by an ability, the source
//! of that mana is the source of that ability".
//!
//! The mana such a payment may spend is the mana a mark says such a permanent made ([`super::marked`]).
//! Its sources are the permanents that would mark theirs, and of the pool it sees only the marked mana.
//!
//! [CR 106.3]: https://yawgatog.com/resources/magic-rules/#R1063
//!
//! Implements: none. The module above declares the rules of mana that remembers.

use super::Paying;
use super::marked::marks_of;
use crate::bitboard::Bitboard;
use crate::card::{Castings, Face};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::mana::KINDS;
use crate::state::{State, Zone, ZoneKey};
use crate::table::{Capability, GameTable};
use vellum_kernel::Number as _;
use vellum_kernel::mana_memory::marks::{ManaMark, asks_snow_to_cast};

/// Whether only some mana pays for a spell cast as `face` with the options `costs`, so that the
/// mana the player could make for anything does not say whether they can cast it: the mana of
/// permanents of one subtype or card type, of snow permanents for the {S} of a cost, or of lands
/// that make no more than is spent ([`super::from_lands`]).
#[inline]
pub(crate) fn limits_mana<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    face: &Face,
    costs: Castings,
) -> bool {
    t.can(Capability::MarksMana)
        && (only_marks(t, face, costs) != 0
            || asks_snow_to_cast(face)
            || super::from_lands::is_under_way(s, t))
}

/// The mark of the mana that alone pays for casting `face` with the options `costs`, or 0.
#[cold]
#[inline(never)]
fn only_marks(t: &GameTable, face: &Face, costs: Castings) -> u8 {
    let from_options = (costs.listed(face))
        .filter_map(vellum_card::CastingOption::mana_from)
        .filter_map(|from| t.mana_mark(ManaMark::Subtype(from)));
    let from_abilities = (face.abilities.iter())
        .filter_map(vellum_card::Ability::spends_only_mana_from)
        .filter_map(|types| t.mana_mark(ManaMark::Types(types)));
    let from_basic_lands = (face.abilities.iter())
        .filter(|ability| ability.spends_only_mana_from_basic_lands())
        .filter_map(|_| t.mana_mark(ManaMark::BasicLand));
    from_options
        .chain(from_abilities)
        .chain(from_basic_lands)
        .fold(0, |marks, mark| marks | 1 << mark)
}

impl<L: Layout> Paying<L> {
    /// The same payment, for casting `face` with the options `costs`, which may say what makes the
    /// only mana that pays for it.
    #[inline]
    pub(super) fn limited_by(self, t: &GameTable, face: &Face, costs: Castings) -> Self {
        if !t.can(Capability::MarksMana) {
            return self;
        }
        let only = only_marks(t, face, costs);
        Paying { only, ..self }.for_snow_costs(t, face)
    }

    /// Whether only some of the player's mana may pay for it, or for its {S} symbols, so that how
    /// much mana they have does not say whether they can pay. So for one that spends all the mana
    /// it makes.
    #[inline]
    pub(crate) fn is_limited(&self) -> bool {
        self.limits_sources() || self.spends_all_made
    }

    /// Whether only the mana of some sources may pay for it, or for its {S} symbols.
    #[inline]
    pub(in crate::mana) fn limits_sources(&self) -> bool {
        self.only | self.snow != 0
    }

    /// Whether only some of the player's mana may pay for any of it ([`Paying::refused_sources`]).
    #[inline]
    pub(crate) fn refuses_sources(&self) -> bool {
        self.only != 0
    }

    /// What `player` has that makes no mana this payment may spend: the permanents they control
    /// whose mana would not have its mark, and the cards in their hand, which are no permanents.
    #[cold]
    #[inline(never)]
    pub(in crate::mana) fn refused_sources(
        &self,
        s: &State<L>,
        t: &GameTable,
        player: Seat,
    ) -> Bitboard<L::Slot> {
        let mut refused = s.zone(ZoneKey::Of(player, Zone::Hand));
        for (slot, _) in crate::mana::sources::controlled(s, player) {
            if marks_of(s, t, s.object_ref(slot)) & self.only != self.only {
                refused.insert(slot);
            }
        }
        refused
    }

    /// How much floating mana of each kind this payment may spend of `player`'s, but for the mana
    /// that remembers a restriction.
    #[inline]
    pub(in crate::mana) fn pool(&self, s: &State<L>, player: Seat) -> [L::Mana; KINDS] {
        if self.only == 0 {
            s.player(player).mana().amounts()
        } else {
            self.marked_pool(s, player)
        }
    }

    #[cold]
    #[inline(never)]
    fn marked_pool(&self, s: &State<L>, player: Seat) -> [L::Mana; KINDS] {
        let mut pool = [L::Mana::ZERO; KINDS];
        for m in s.player(player).marked_mana() {
            if m.marks & self.only == self.only {
                pool[m.color.index()] += L::Mana::from(m.chosen_type);
            }
        }
        pool
    }
}
