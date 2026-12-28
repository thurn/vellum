//! What a payment's mana abilities leave for the other costs of the spell: permanents that must
//! still be untapped, and cards of the payer's graveyard
//! or hand.
//!
//! Implements: none. Reads the spell being paid for.

use super::Paying;
use crate::bitboard::Bitboard;
use crate::card::{Castings, CostAction, CostPart, Face, FaceIx, Keywords, Types};
use crate::casting::parts::escalate;
use crate::casting::splice;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{StackEntry, StackItem, State, Zone, ZoneKey};
use crate::table::{Capability, GameTable};

/// What no mana ability activated for a payment may take or reveal, in a game with one that
/// could: cards of the payer's graveyard or hand ([`crate::table::Capability::CardOutlet`],
/// [`crate::table::reveal_mana`]), or permanents an activation still has to move.
#[derive(Clone, Copy, Debug)]
pub(super) enum Spared<L: Layout> {
    None,
    /// The card being cast, which is on the stack by the time its mana is paid.
    Card(L::Slot),
    /// Every card of the graveyard and the card being cast, for a spell with delve. Its caster exiles cards for its generic mana before
    /// they activate mana abilities, and how many was settled without counting such an ability.
    All(L::Slot),
    /// The permanents that an activation's cost sacrifices or exiles once its mana is paid,
    /// one twice where there is only one ([`crate::casting::spare_moved`]). They may still be
    /// tapped for that mana.
    Moved(L::Slot, L::Slot),
}

/// Whether `entry` is an ability whose cost untaps permanents its payer chooses.
#[inline]
pub(super) fn untaps<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> bool {
    t.can(Capability::ActivationSacrifice)
        && matches!(entry.item, StackItem::Activated { .. })
        && (entry.ability_in(t)).is_some_and(|a| a.cost().chosen_untap().is_some())
}

impl<L: Layout> Spared<L> {
    #[inline]
    pub(super) fn for_casting(s: &State<L>, t: &GameTable, slot: L::Slot, face: FaceIx) -> Self {
        let spared = if t.can(Capability::CardOutlet) {
            Self::casting(s, t, slot, face)
        } else if t.can(Capability::RemembersMana) {
            Self::Card(slot)
        } else {
            Self::None
        };
        // The permanent whose sacrifice settles the spell's X is sacrificed after its mana.
        let paid = (t.can(Capability::XTargets))
            .then(|| crate::casting::spell_paid(s, t, slot))
            .flatten();
        paid.map_or(spared, |paid| Self::Moved(paid, paid))
    }

    #[cold]
    #[inline(never)]
    #[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
    pub(super) fn casting(s: &State<L>, t: &GameTable, slot: L::Slot, face: FaceIx) -> Self {
        let face = s.copiable(slot).turned(t, face).face(t);
        if face.keywords.contains(Keywords::DELVE) {
            Self::All(slot)
        } else {
            Self::Card(slot)
        }
    }
}

impl<L: Layout> Paying<L> {
    /// What no mana ability `player` activates for this payment may take or reveal.
    #[inline]
    pub(crate) fn spared(self, s: &State<L>, player: Seat) -> Bitboard<L::Slot> {
        match self.spared {
            Spared::None => Bitboard::EMPTY,
            Spared::Card(slot) => Bitboard::single(slot),
            Spared::All(slot) => {
                s.zone(ZoneKey::Of(player, Zone::Graveyard)) | Bitboard::single(slot)
            }
            Spared::Moved(one, other) => Bitboard::single(one) | Bitboard::single(other),
        }
    }

    /// [`Paying::spared`] without the permanents that an activation's cost moves, which the
    /// payment may still tap.
    #[inline]
    pub(crate) fn spared_cards(self, s: &State<L>, player: Seat) -> Bitboard<L::Slot> {
        match self.spared {
            Spared::Moved(..) => Bitboard::EMPTY,
            Spared::None | Spared::Card(_) | Spared::All(_) => self.spared(s, player),
        }
    }

    /// The same payment, in which no mana ability moves `one` or `other`.
    #[inline]
    pub(crate) fn sparing(mut self, one: L::Slot, other: L::Slot) -> Self {
        self.spared = Spared::Moved(one, other);
        self
    }

    /// The permanents [`Paying::sparing`] named, if it did.
    #[inline]
    pub(crate) fn moved(self) -> Option<(L::Slot, L::Slot)> {
        match self.spared {
            Spared::Moved(one, other) => Some((one, other)),
            Spared::None | Spared::Card(_) | Spared::All(_) => None,
        }
    }

    /// Keep the spell's tap requirement when planning its mana. A source that could pay
    /// that cost cannot be exchanged freely for another that makes the same mana.
    pub(crate) fn with_tap_cost(
        mut self,
        s: &State<L>,
        t: &GameTable,
        slot: L::Slot,
        face: FaceIx,
        def: &Face,
        costs: Castings,
    ) -> Self {
        let taps = |part: &CostPart| part.required_tap().is_some();
        if splice::cost_parts(s, t, slot, def, costs).any(taps)
            || escalate::part_of(t, def, costs).is_some_and(taps)
        {
            self.tap_cost = Some((slot, face, costs));
        }
        self
    }

    /// The same payment, of a cost that then untaps permanents its payer chooses if `untaps`
    /// (`CostPart::untap_n`). A payment that taps one of those for its mana may leave the cost
    /// payable where one that taps a land for the same mana does not.
    #[inline]
    pub(crate) fn setting_permanents_apart(self, untaps: bool) -> Self {
        Paying { untaps, ..self }
    }

    /// The permanents of `player` that are more than lands, which a cost that untaps permanents
    /// may tell from the lands that make the same mana.
    #[cold]
    #[inline(never)]
    fn untap_candidates(s: &State<L>, player: Seat) -> Bitboard<L::Slot> {
        crate::mana::sources::controlled(s, player)
            .filter(|(_, d)| d.types != Types::LAND)
            .map(|(slot, _)| slot)
            .collect()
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
        if self.untaps {
            return Some(Self::untap_candidates(s, player));
        }
        let (slot, face, costs) = self.tap_cost?;
        let def = s.copiable(slot).turned(t, face).face(t);
        let mut eligible = Bitboard::EMPTY;
        for chosen in splice::cost_parts(s, t, slot, def, costs)
            .chain(escalate::part_of(t, def, costs))
            .filter_map(CostPart::required_tap)
        {
            eligible |=
                crate::casting::parts::candidates(s, t, player, slot, CostAction::Tap, chosen);
        }
        Some(eligible)
    }
}
