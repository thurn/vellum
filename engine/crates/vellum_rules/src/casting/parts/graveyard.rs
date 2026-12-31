//! The parts of one spell's cost that take cards of its caster's graveyard together, where one of
//! them collects evidence. Each card pays for one part, so evidence 10 collected rather than paying
//! a mana cost and evidence 6 as an additional cost take two sets with no card in common (see
//! [CR 601.2h]): "The player pays the total cost. ... Partial payments are not allowed."
//!
//! Implements: none. Shares out the cards that the rules of the parent module have paid.
//!
//! [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h

use std::collections::BTreeSet;

use crate::bitboard::Bitboard;
use crate::card::{Castings, Cost, CostPart, Face, Measure};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{State, Zone, ZoneKey};
use crate::table::GameTable;
use vellum_kernel::UnsignedNumber as _;

use super::super::splice;
use super::candidates;

/// `part` with evidence of the mana value of a spell's targets read as evidence `x`, the X the
/// spell keeps for it once its targets are chosen ([`Measure::TargetsManaValue`]).
#[inline]
pub(super) fn with_targets(part: &'static CostPart, x: u8) -> &'static CostPart {
    if part.is_evidence_of_targets() {
        &Cost::collect_evidence(x).parts()[0]
    } else {
        part
    }
}

/// The evidence that the targets of the spell of the card in `spell` ask for: 0 before it is on
/// the stack, and before they are chosen.
pub(in crate::casting) fn targets_evidence<L: Layout>(s: &State<L>, spell: L::Slot) -> u8 {
    (s.stack().last())
        .filter(|entry| entry.spell().is_some_and(|object| object.slot == spell))
        .map_or(0, |entry| entry.x.to_u8_saturating())
}

/// Whether `part` collects evidence, of a number or of what its spell targets.
pub(in crate::casting) fn collects(part: &CostPart) -> bool {
    part.evidence().is_some() || part.is_evidence_of_targets()
}

/// What some parts of a cost take from their payer's graveyard.
#[derive(Clone)]
pub(in crate::casting) struct Share<L: Layout> {
    /// The parts that take a number of cards, each with the cards it accepts.
    counted: Vec<(u32, Bitboard<L::Slot>)>,
    /// The mana value each part that collects evidence asks for.
    evidence: Vec<u8>,
}

impl<L: Layout> Share<L> {
    /// Of `parts`, of the cost of the spell of the card in `spell`, with `x` the X it keeps: the
    /// evidence its targets ask for, or how many cards "exile X cards from your graveyard" takes.
    pub(in crate::casting) fn of(
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        spell: L::Slot,
        parts: impl Iterator<Item = &'static CostPart>,
        x: u8,
    ) -> Self {
        let mut share = Share {
            counted: Vec::new(),
            evidence: Vec::new(),
        };
        for part in parts {
            let CostPart::Chosen(action, chosen) = with_targets(part, x) else {
                continue;
            };
            if let Measure::Count(n @ 1..) = chosen.measure
                && chosen.zone == Zone::Graveyard
            {
                let able = candidates(s, t, player, spell, *action, chosen);
                share.count(n.into(), able);
            } else if chosen.measure == Measure::ExactlyX && chosen.zone == Zone::Graveyard {
                let able = candidates(s, t, player, spell, *action, chosen);
                share.count(x.into(), able);
            } else if let Measure::TotalManaValue(n @ 1..) = chosen.measure {
                share.evidence.push(n);
            }
        }
        share
    }

    /// Of every part of casting `face` with `costs`.
    pub(in crate::casting) fn of_spell(
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        spell: L::Slot,
        face: &Face,
        costs: Castings,
        x: u8,
    ) -> Self {
        Self::of(
            s,
            t,
            player,
            spell,
            splice::cost_parts(s, t, spell, face, costs),
            x,
        )
    }

    /// A part before the others, which takes `n` of `able`.
    pub(super) fn count_first(&mut self, n: u32, able: Bitboard<L::Slot>) {
        self.counted.insert(0, (n, able));
    }

    /// A part more, which takes `n` of `able`.
    pub(super) fn count(&mut self, n: u32, able: Bitboard<L::Slot>) {
        self.counted.push((n, able));
    }

    /// Whether a part collects evidence. Parts that only take numbers of cards are shared out by
    /// `costs_fit`.
    pub(in crate::casting) fn collects_evidence(&self) -> bool {
        !self.evidence.is_empty()
    }

    /// Whether no part takes a card.
    pub(super) fn is_empty(&self) -> bool {
        self.counted.is_empty() && self.evidence.is_empty()
    }

    /// Whether there is one part alone, or none.
    pub(super) fn is_single(&self) -> bool {
        self.counted.len() + self.evidence.len() < 2
    }

    /// Whether `cards` pay every part.
    pub(in crate::casting) fn fits(
        &self,
        s: &State<L>,
        t: &GameTable,
        cards: Bitboard<L::Slot>,
    ) -> bool {
        self.fits_beside(s, t, cards, 0, Bitboard::EMPTY)
    }

    /// Whether `cards` pay every part and `left` more evidence, which only `above` of them may
    /// pay. The parts that take a number of cards take the ones of least mana value: with one
    /// such part, no other choice leaves more evidence.
    pub(super) fn fits_beside(
        &self,
        s: &State<L>,
        t: &GameTable,
        mut cards: Bitboard<L::Slot>,
        left: u8,
        above: Bitboard<L::Slot>,
    ) -> bool {
        for &(n, able) in &self.counted {
            let mut least = s
                .unstacked(able & cards)
                .sorted(|slot| (s.mana_value(t, slot), slot))
                .into_iter();
            for _ in 0..n {
                let Some((_, slot)) = least.next() else {
                    return false;
                };
                cards.remove(slot);
            }
        }
        let values = s
            .unstacked(cards)
            .sorted(|slot| slot)
            .into_iter()
            .map(|slot| {
                let value = u8::try_from(s.mana_value(t, slot)).unwrap_or(u8::MAX);
                (value, above.contains(slot))
            });
        let mut needs = Vec::with_capacity(self.evidence.len() + 1);
        needs.push(left);
        needs.extend_from_slice(&self.evidence);
        shares(values, needs)
    }
}

/// The cards of `player`'s graveyard that may pay for the spell of the card in `spell`, which has
/// left the graveyard for the stack by then.
pub(in crate::casting) fn cards<L: Layout>(
    s: &State<L>,
    player: Seat,
    spell: L::Slot,
) -> Bitboard<L::Slot> {
    let mut cards = s.zone(ZoneKey::Of(player, Zone::Graveyard));
    cards.remove(spell);
    cards.filter(|slot| s.card_behind(slot).is_some())
}

/// Count the other matching cards as the cost is determined (see [CR 601.2f]). The spell
/// has already moved to the stack (see [CR 601.2a]): "a player first moves that card (or
/// that copy of a card) from where it is to the stack." During a preview [`cards`] excludes
/// the same object and keeps all other copies.
///
/// [CR 601.2a]: https://yawgatog.com/resources/magic-rules/#R6012a
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
#[cold]
#[inline(never)]
pub(in crate::casting) fn mana<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    spell: L::Slot,
    face: &Face,
    costs: Castings,
) -> u64 {
    use crate::filter::Evaluate as _;
    let mut more = 0;
    for part in face.cost_parts(costs, t.keyed_grants()) {
        if let CostPart::ManaForOthersInGraveyard(filter) = part {
            let matching = cards(s, player, spell)
                .filter(|slot| filter.matches(s, t, slot, player, &s.words_as_spell(spell)));
            more += u64::from(s.unstacked(matching).count());
        }
    }
    more
}

/// Whether some of `values` can be given to each of `needs` so that they reach it, each value to
/// one of them, and to the first only where the value says it may be. Keeps what each need still
/// lacks after each value, every way it could be given: at most the product of the needs, each
/// counted from 0.
fn shares(values: impl Iterator<Item = (u8, bool)>, needs: Vec<u8>) -> bool {
    if needs.iter().all(|&need| need == 0) {
        return true;
    }
    let mut open = BTreeSet::from([needs]);
    for (value, first) in values.filter(|&(value, _)| value > 0) {
        let mut next = open.clone();
        for lacks in &open {
            for (i, &lack) in lacks.iter().enumerate() {
                if lack == 0 || (i == 0 && !first) {
                    continue;
                }
                let mut given = lacks.clone();
                given[i] = lack.saturating_sub(value);
                if given.iter().all(|&lack| lack == 0) {
                    return true;
                }
                next.insert(given);
            }
        }
        open = next;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::shares;

    fn all(values: &[u8], needs: &[u8]) -> bool {
        shares(values.iter().map(|&value| (value, true)), needs.to_vec())
    }

    #[test]
    fn each_card_pays_for_one_part() {
        assert!(all(&[6, 5, 5], &[10, 6]));
        assert!(!all(&[6, 5, 4], &[10, 6]), "15 in all is one short");
        assert!(
            !all(&[9, 9], &[10, 6]),
            "18 in all, but no two disjoint sets"
        );
        assert!(all(&[], &[0, 0]) && !all(&[], &[1]));
    }

    #[test]
    fn a_card_below_the_last_pick_pays_only_for_the_other_parts() {
        let values = [(6, false), (4, true)];
        assert!(shares(values.into_iter(), vec![4, 6]));
        assert!(!shares(values.into_iter(), vec![6, 4]));
    }
}
