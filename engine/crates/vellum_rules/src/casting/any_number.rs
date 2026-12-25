//! What a spell's caster gives up to reduce its cost, where it may be any number of objects:
//! permanents to sacrifice, cards in hand to exile or creatures to tap
//! ([`vellum_card::AnyNumber`]). It says which objects qualify, and which of them the payment
//! could spend instead. `reduced` asks for them and pays them.
//!
//! Each object is given up once. One that makes mana either pays for the spell or reduces its
//! cost (see CR 601.2h): a creature tapped for mana can't be tapped again, and a card exiled
//! from hand for its own mana ability is no longer there to exile.
//!
//! Implements: none. Finds the objects for the additional costs that `reduced` pays.

use crate::bitboard::Bitboard;
use crate::card::{AbilityKind, AnyNumber, CostAction, Face, Words};
use crate::continuous::rule_change::too_new_to_tap;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{CastKind, CastStep, Pending, StackEntry, StackItem, State};
use crate::table::{Capability, GameTable, is_hand_mana};

use super::reduced::{cheapest_first, held, outlet_fodder, spendable};
use super::{convoke, parts, steps::top};

/// What a spell's caster may give up any number of, with the colors its mana cost asks for, a
/// bit per [`crate::card::ManaColor`]: a source of one of them is given up last.
#[derive(Clone, Copy)]
pub(in crate::casting) struct Gives {
    pub(super) what: AnyNumber,
    colors: u8,
    /// Whether the creatures may instead be tapped for convoke, which the spell has.
    convokes: bool,
}

/// What `player`, casting the card in `spell` as `face`, may give up any number of for a lower cost.
pub(super) fn gives<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    spell: L::Slot,
    face: &Face,
) -> Option<Gives> {
    let what = face.casting.iter().find_map(|option| option.any_number())?;
    let symbols = face.cost.symbols[..5].iter().zip(0u8..);
    let colors = symbols
        .filter(|(n, _)| **n > 0)
        .fold(0, |colors, (_, bit)| colors | (1 << bit));
    let convokes = matches!(what.action, CostAction::Tap)
        && t.can(Capability::PaysWithObjects)
        && convoke::part_of(s, t, player, spell, face) == Some(convoke::CONVOKE_PART);
    Some(Gives {
        what,
        colors,
        convokes,
    })
}

/// [`gives`] of the spell `entry`.
#[allow(clippy::disallowed_methods, reason = "the face being cast")]
pub(super) fn gives_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
) -> Option<Gives> {
    let StackItem::Spell {
        object, card, face, ..
    } = entry.item
    else {
        return None;
    };
    let face = t.def(card).face(face);
    gives(s, t, entry.controller(), object.slot, face)
}

/// What the caster is choosing any number of to give up for a lower cost, with the words its
/// filter is read through, for the prompt and for the search's policies.
#[cold]
#[inline(never)]
pub fn giving_up_any_number<L: Layout>(s: &State<L>, t: &GameTable) -> Option<(AnyNumber, Words)> {
    let Pending::Casting(c) = s.pending() else {
        return None;
    };
    if c.step != CastStep::Reduced || !matches!(c.kind, CastKind::Spell(_)) {
        return None;
    }
    let entry = top(s);
    Some((gives_of(s, t, entry)?.what, s.entry_words(entry)))
}

/// Whether the objects given up leave the payment entirely once chosen: a creature to tap must
/// still be untapped and a card in hand still there as the cost is paid. A permanent to
/// sacrifice may tap for mana first (see CR 601.2g).
fn is_set_aside(action: CostAction) -> bool {
    !matches!(action, CostAction::Sacrifice)
}

impl Gives {
    /// The objects `player` may give up for the spell in `spell`, which is never one of them.
    pub(super) fn candidates<L: Layout>(
        self,
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        spell: L::Slot,
    ) -> Bitboard<L::Slot> {
        let chosen = self.what.taking(1);
        parts::candidates(s, t, player, spell, self.what.action, &chosen)
    }

    /// The objects among `chosen`, to be given up for the spell, that the payment may not spend.
    pub(super) fn held<L: Layout>(
        self,
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        chosen: Bitboard<L::Slot>,
    ) -> Bitboard<L::Slot> {
        if is_set_aside(self.what.action) {
            chosen
        } else {
            held(s, t, player, chosen)
        }
    }

    /// The objects among `among` whose loss could take mana away from the payment.
    pub(super) fn spendable<L: Layout>(
        self,
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        among: Bitboard<L::Slot>,
    ) -> Bitboard<L::Slot> {
        if !is_set_aside(self.what.action) {
            return spendable(s, t, player, among);
        }
        among.filter(|slot| self.makes(s, t, slot).is_some())
            | (among & outlet_fodder(s, t, player, |_| true))
    }

    /// `spendable` in the order to give them up in: an object that only another permanent's
    /// mana ability takes first, then the sources of the least mana, and those of a color the
    /// spell needs last.
    pub(super) fn cheapest_first<L: Layout>(
        self,
        s: &State<L>,
        t: &GameTable,
        spendable: Bitboard<L::Slot>,
    ) -> Vec<L::Slot> {
        if !is_set_aside(self.what.action) {
            return cheapest_first(s, t, spendable);
        }
        let mut order: Vec<L::Slot> = spendable.sorted(|slot| slot).into_iter().collect();
        vellum_kernel::sorting::by_key(&mut order, |&slot| {
            let (colors, amount) = self.makes(s, t, slot).unwrap_or((0, 0));
            (colors & self.colors != 0, amount)
        });
        order
    }

    /// The colors and the most mana that the object in `slot` could pay the spell's cost with now,
    /// if it could pay any: by a mana ability its player could activate, or as a creature that
    /// the spell's convoke may tap for a symbol of its own color (see CR 702.51a). A creature that
    /// came under their control this turn can't use an ability with {T} (see CR 302.6), and is
    /// tapped for the cost all the same.
    fn makes<L: Layout>(self, s: &State<L>, t: &GameTable, slot: L::Slot) -> Option<(u8, u8)> {
        let in_hand = matches!(self.what.action, CostAction::Exile);
        s.abilities(t, slot)
            .filter(|(_, a)| {
                if in_hand {
                    is_hand_mana(a)
                } else {
                    a.kind() == AbilityKind::Mana
                        && !(a.cost().parts().contains(&crate::card::CostPart::TAP)
                            && too_new_to_tap(s, t, slot, s.derived(slot)))
                }
            })
            .map(|(_, a)| (a.produces().colors, a.produces().amount))
            .chain(self.convokes.then(|| (s.derived(slot).colors.0, 1)))
            .reduce(|(colors, most), (more, amount)| (colors | more, most.max(amount)))
    }
}
