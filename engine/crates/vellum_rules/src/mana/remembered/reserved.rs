//! What a payment's mana abilities leave for the other costs of the spell: permanents that must
//! still be untapped, and cards of the payer's graveyard.
//!
//! Implements: none. Reads the spell being paid for.

use super::Paying;
use crate::bitboard::Bitboard;
use crate::card::{Castings, CostAction, CostPart, Face, FaceIx, Keywords};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{State, Zone, ZoneKey};
use crate::table::GameTable;

/// The cards of the payer's graveyard that no mana ability may exile for a payment, in a game
/// with one that could ([`crate::table::Capability::GraveyardOutlet`]).
#[derive(Clone, Copy, Debug)]
pub(super) enum Spared<L: Layout> {
    None,
    /// The card being cast from there, which is on the stack by the time its mana is paid.
    Card(L::Slot),
    /// Every card, for a spell with delve. Its caster exiles cards for its generic mana before
    /// they activate mana abilities, and how many was settled without counting such an ability.
    All,
}

impl<L: Layout> Spared<L> {
    #[cold]
    #[inline(never)]
    #[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
    pub(super) fn casting(s: &State<L>, t: &GameTable, slot: L::Slot, face: FaceIx) -> Self {
        let face = s.copiable(slot).turned(t, face).face(t);
        if face.keywords.contains(Keywords::DELVE) {
            Self::All
        } else if s.object(slot).zone() == Zone::Graveyard {
            Self::Card(slot)
        } else {
            Self::None
        }
    }
}

impl<L: Layout> Paying<L> {
    /// The cards of `player`'s graveyard that no mana ability may exile for this payment.
    #[inline]
    pub(crate) fn spared(self, s: &State<L>, player: Seat) -> Bitboard<L::Slot> {
        match self.spared {
            Spared::None => Bitboard::EMPTY,
            Spared::Card(slot) => Bitboard::single(slot),
            Spared::All => s.zone(ZoneKey::Of(player, Zone::Graveyard)),
        }
    }

    /// Keep the spell's tap requirement when planning its mana. A source that could pay
    /// that cost cannot be exchanged freely for another that makes the same mana.
    pub(crate) fn with_tap_cost(
        mut self,
        t: &GameTable,
        slot: L::Slot,
        face: FaceIx,
        def: &Face,
        costs: Castings,
    ) -> Self {
        if def
            .cost_parts(costs, t.keyed_grants())
            .any(|part| part.required_tap().is_some())
        {
            self.tap_cost = Some((slot, face, costs));
        }
        self
    }

    /// Sources that could also pay one of the spell's mandatory taps (see CR 118.3).
    #[allow(
        clippy::disallowed_methods,
        reason = "only the face being cast contributes the chosen spell costs"
    )]
    pub(in crate::mana) fn tap_candidates(
        self,
        s: &State<L>,
        t: &GameTable,
        player: Seat,
    ) -> Option<Bitboard<L::Slot>> {
        let (slot, face, costs) = self.tap_cost?;
        let def = s.copiable(slot).turned(t, face).face(t);
        let mut eligible = Bitboard::EMPTY;
        for chosen in def
            .cost_parts(costs, t.keyed_grants())
            .filter_map(CostPart::required_tap)
        {
            eligible |=
                crate::casting::parts::candidates(s, t, player, slot, CostAction::Tap, chosen);
        }
        Some(eligible)
    }
}
