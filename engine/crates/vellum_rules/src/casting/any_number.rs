//! What a spell's caster gives up to reduce its cost, where it may be any number of objects:
//! permanents to sacrifice, cards in hand or in the graveyard to exile, or creatures to tap
//! ([`vellum_card::AnyNumber`]). It says which objects qualify, and which of them the payment
//! could spend instead. `reduced` asks for them and pays them.
//!
//! Each object is given up once. One that makes mana either pays for the spell or reduces its
//! cost (see CR 601.2h): a creature tapped for mana can't be tapped again, and a card exiled
//! from hand for its own mana ability is no longer there to exile.
//!
//! Implements: none. Finds the objects for the additional costs that `reduced` pays.

use crate::bitboard::Bitboard;
use crate::card::{AbilityKind, AnyNumber, Castings, CostAction, Face, Words};
use crate::continuous::rule_change::{tap_abilities_banned, too_new_to_tap};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{CastKind, CastStep, Casting, Pending, StackEntry, StackItem, State, Zone};
use crate::table::{Capability, GameTable, is_graveyard_mana, is_hand_mana};

use super::parts::graveyard::{self, Share};
use super::reduced::{cheapest_first, completes, held, outlet_fodder, spendable};
use super::{convoke, parts, steps::top};

/// What a spell's caster may give up any number of, with the colors its mana cost asks for, a
/// bit per [`crate::card::ManaColor`]: a source of one of them is given up last.
#[derive(Clone, Copy)]
pub(in crate::casting) struct Gives {
    pub(super) what: AnyNumber,
    /// The face being cast and the costs it is cast for, whose other parts may take cards of the
    /// same graveyard ([`Gives::beside_others`]).
    face: &'static Face,
    costs: Castings,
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
    face: &'static Face,
    costs: Castings,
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
        face,
        costs,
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
        object,
        card,
        face,
        costs,
        ..
    } = entry.item
    else {
        return None;
    };
    let face = t.def(card).face(face);
    gives(s, t, entry.controller(), object.slot, face, costs)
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
/// still be untapped and a card to exile still where it is as the cost is paid. A permanent to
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

    /// As many of the objects as `player` can give up beside the other parts of the spell's cost, or
    /// none if those can't be paid ([`Gives::beside_others`]).
    pub(super) fn most<L: Layout>(
        self,
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        spell: L::Slot,
    ) -> Option<Bitboard<L::Slot>> {
        let order = giving_order(s, t, player, self, self.candidates(s, t, player, spell));
        self.beside_others(s, t, (player, spell), Bitboard::EMPTY, order)
    }

    /// `chosen` with as many of `more`, in that order, as can be given up while the other parts of the
    /// spell's cost can still take their cards from the same graveyard: "exile three other cards
    /// from your graveyard" of a permission to cast it from there. Each card pays for one part (see
    /// [CR 601.2h]): "The player pays the total cost. ... Partial payments are not allowed." None if
    /// `chosen` alone leaves too few. All of them, where nothing is exiled from a graveyard.
    ///
    /// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
    pub(super) fn beside_others<L: Layout>(
        self,
        s: &State<L>,
        t: &GameTable,
        (player, spell): (Seat, L::Slot),
        chosen: Bitboard<L::Slot>,
        more: impl IntoIterator<Item = L::Slot>,
    ) -> Option<Bitboard<L::Slot>> {
        let mut set = chosen;
        if self.what.zone != Zone::Graveyard {
            more.into_iter().for_each(|slot| set.insert(slot));
            return Some(set);
        }
        let share = Share::of_spell(s, t, player, spell, self.face, self.costs, 0);
        let cards = graveyard::cards(s, player, spell);
        if !share.fits(s, t, cards & !set) {
            return None;
        }
        for slot in more {
            let mut with = set;
            with.insert(slot);
            if share.fits(s, t, cards & !with) {
                set = with;
            }
        }
        Some(set)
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
        let mut order: Vec<L::Slot> = spendable
            .one_per_stack()
            .sorted(|slot| slot)
            .into_iter()
            .collect();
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
        s.abilities(t, slot)
            .filter(|(_, a)| {
                if self.what.zone == Zone::Hand {
                    is_hand_mana(a)
                } else if self.what.zone == Zone::Graveyard {
                    is_graveyard_mana(a)
                } else {
                    a.kind() == AbilityKind::Mana
                        && !(a.cost().parts().contains(&crate::card::CostPart::TAP)
                            && (too_new_to_tap(s, t, slot, s.derived(slot))
                                || tap_abilities_banned(s, t, slot)))
                }
            })
            .map(|(_, a)| (a.produces().colors, a.produces().amount))
            .chain(self.convokes.then(|| (s.derived(slot).colors.0, 1)))
            .reduce(|(colors, most), (more, amount)| (colors | more, most.max(amount)))
    }
}

/// `reduced`'s choice of cards in the graveyard, where another part of the cost may take cards too: those
/// that leave enough for it, with which the spell can still be paid for by giving up more.
#[cold]
#[inline(never)]
pub(super) fn offered_from_graveyard<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    gives: Gives,
    chosen: Bitboard<L::Slot>,
    left: Bitboard<L::Slot>,
    payable: &dyn Fn(Bitboard<L::Slot>) -> Result<bool, Full>,
) -> Result<Bitboard<L::Slot>, Full> {
    let cast = (c.player, top(s).spell().expect("a spell").slot);
    let order = giving_order(s, t, c.player, gives, left);
    let mut able = Bitboard::EMPTY;
    for &candidate in &order {
        let mut with = chosen;
        with.insert(candidate);
        let others = order.iter().copied().filter(|&slot| slot != candidate);
        if let Some(most) = gives.beside_others(s, t, cast, with, others) {
            let more: Vec<_> =
                (order.iter().copied().filter(|&slot| most.contains(slot))).collect();
            if completes::<L>(with, &more, payable)? {
                able.insert(candidate);
            }
        }
    }
    Ok(able)
}

/// `among` in the order to give them up in: those that take no mana away first ([`Gives::spendable`]).
fn giving_order<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    gives: Gives,
    among: Bitboard<L::Slot>,
) -> Vec<L::Slot> {
    let spend = gives.spendable(s, t, player, among);
    let mut order: Vec<L::Slot> = (among & !spend)
        .one_per_stack()
        .sorted(|slot| slot)
        .into_iter()
        .collect();
    order.extend(gives.cheapest_first(s, t, spend));
    order
}
