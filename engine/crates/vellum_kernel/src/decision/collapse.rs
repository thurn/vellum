//! Keeps one candidate from each group of interchangeable objects (architecture §7.2).
//!
//! Implements: none. Groups choices that lead to equivalent game states.

use std::cell::OnceCell;

use crate::bitboard::Bitboard;
use crate::layout::Layout;
use crate::state::{State, Zone};

/// Collapses interchangeable objects to one candidate each (§7.2). Keeps the first
/// permanent in battlefield order, the first card of a run in graveyard order or, for other
/// objects, the lowest slot. The comparison
/// ignores incarnation, timestamp and battlefield position. It compares the card, face,
/// owner, counters, flags, copy, link, chosen value and other game state. An object
/// another record of the state names ([`State::named`]: a target on the stack, a blocked
/// attacker, what a card is exiled with) is never collapsed with another, since its
/// signature doesn't show what refers to it.
///
/// Nor is a face-down permanent: whether two are the same card is hidden from all but their
/// controller (see [CR 708.5](https://yawgatog.com/resources/magic-rules/#R7085)): "You can't look
/// at face-down cards in any other zone or face-down spells or permanents controlled by
/// another player." Offering one of them, not both, would tell the other player.
///
/// Nor are two copies of a card that different players know: in a hidden zone
/// (see [CR 400.2](https://yawgatog.com/resources/magic-rules/#R4002)), "Library and hand are
/// hidden zones, even if all the cards in one such zone happen to be revealed", a copy the
/// other player has seen and one they haven't lead to different games, as playing the one they
/// know tells them nothing new and leaves them the other unknown.
///
/// Inlined, so the common set of fewer than two candidates returns at once; the comparison
/// is out of line, where it saved its registers on every call before that test.
#[inline]
pub fn collapse<L: Layout>(s: &State<L>, candidates: Bitboard<L::Slot>) -> Bitboard<L::Slot> {
    if !candidates.several() {
        return candidates;
    }
    collapse_several(s, candidates)
}

/// [`collapse`] of two or more candidates.
#[inline(never)]
fn collapse_several<L: Layout>(s: &State<L>, candidates: Bitboard<L::Slot>) -> Bitboard<L::Slot> {
    collapse_with(s, candidates.iter(), |slot, kept| {
        if s.object(slot).zone() == Zone::Graveyard {
            return earlier_in_graveyard(s, slot, kept);
        }
        // Off the battlefield both indices carry the same sentinel.
        s.object(slot).battlefield_index < s.object(kept).battlefield_index
    })
}

/// Whether `a` comes before `b`, another card of its graveyard, in that graveyard. See CR 404.2:
/// "A player can examine the cards in any graveyard at any time but normally can't change their
/// order." Keeping the first copy of a run leaves the others adjacent once it is chosen, so they
/// are still one candidate for the next choice. Keeping one from the middle would split them.
#[cold]
#[inline(never)]
fn earlier_in_graveyard<L: Layout>(s: &State<L>, a: L::Slot, b: L::Slot) -> bool {
    let pile = s.graveyard(s.object(a).pile_seat());
    pile.iter().find(|&&slot| slot == a || slot == b) == Some(&a)
}

/// Whether two object slots are represented by one candidate (architecture §7.2). Read-only
/// payment previews use the same equivalence as real decisions, including named objects.
pub fn interchangeable<L: Layout>(s: &State<L>, a: L::Slot, b: L::Slot) -> bool {
    !collapse(s, Bitboard::single(a) | Bitboard::single(b)).several()
}

/// Collapses interchangeable objects, keeping the first in the caller's order.
pub fn collapse_in_order<L: Layout>(
    s: &State<L>,
    slots: impl Iterator<Item = L::Slot>,
) -> Bitboard<L::Slot> {
    collapse_with(s, slots, |_, _| false)
}

#[inline]
fn collapse_with<L: Layout>(
    s: &State<L>,
    slots: impl Iterator<Item = L::Slot>,
    prefer: impl Fn(L::Slot, L::Slot) -> bool,
) -> Bitboard<L::Slot> {
    let hidden = |slot: L::Slot| matches!(s.object(slot).zone(), Zone::Hand | Zone::Library);
    let known = |slot: L::Slot| hidden(slot).then(|| s.who_knows(slot));
    // Found only once two candidates are of one card: until then every one is kept, named by
    // another record or not.
    let named = OnceCell::new();
    let named_in_hidden_zone = OnceCell::new();
    let mut kept = Bitboard::EMPTY;
    // A bit for each card met, which some cards share. A card whose bit is new is the first of
    // its kind, and most candidates are, so only the others are compared with the ones kept.
    let mut met = 0u64;
    slots.for_each(|slot| {
        let bit = 1u64 << (s.definition(slot).key().index() % 64);
        let new = met & bit == 0;
        met |= bit;
        // The signature holds the card, so objects of other cards are told apart without
        // building theirs.
        let of_card = |k: L::Slot| s.definition(k).key() == s.definition(slot).key();
        if new || s.object(slot).face().is_face_down() || !kept.any(of_card) {
            kept.insert(slot);
            return;
        }
        // The signature holds the zone too, so a match for a hidden card is hidden as well.
        let named = if hidden(slot) {
            *named_in_hidden_zone.get_or_init(|| s.named_in_hidden_zone())
        } else {
            *named.get_or_init(|| s.named())
        };
        if !named.contains(slot)
            && let Some(previous) = kept.iter().find(|&k| {
                !named.contains(k)
                    && of_card(k)
                    && known(k) == known(slot)
                    && s.same_signature(k, slot)
                    && (s.object(slot).zone() != Zone::Graveyard
                        || same_graveyard_run(s, named, k, slot))
            })
        {
            if !prefer(slot, previous) {
                return;
            }
            kept.remove(previous);
        }
        kept.insert(slot);
    });
    kept
}

/// Removing either copy must leave the same cards in the same order. See CR 404.2:
/// "A player can examine the cards in any graveyard at any time but normally can't
/// change their order." Only an uninterrupted run of interchangeable copies qualifies.
#[cold]
#[inline(never)]
fn same_graveyard_run<L: Layout>(
    s: &State<L>,
    named: Bitboard<L::Slot>,
    a: L::Slot,
    b: L::Slot,
) -> bool {
    let mut between = false;
    for &slot in s.graveyard(s.object(a).pile_seat()) {
        if slot == a || slot == b {
            if between {
                return true;
            }
            between = true;
        } else if between && (named.contains(slot) || !s.same_signature(a, slot)) {
            return false;
        }
    }
    false
}
