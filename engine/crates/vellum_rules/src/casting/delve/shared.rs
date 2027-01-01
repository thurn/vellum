//! How the cards of a graveyard are split between delve and the mana abilities that exile them: a
//! card whose own mana ability exiles it from there, and one that the cost of another's mana
//! ability takes, as "{T}, Forage" does. Each card pays in one way only, so the casting steps ask
//! whether some split pays.
//!
//! Implements: none. Finds the cards that delve, which the module above implements, can leave.

use crate::bitboard::Bitboard;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::mana::{self, Outlet};
use crate::state::{State, Zone};
use crate::table::{Capability, GameTable};

/// The most sets of cards left for mana abilities that [`Split::pays`] tries. Past these, it says
/// no to a cost a payment could make, never yes to one it cannot.
const TRIES: u32 = 64;

/// The cards of a graveyard while a spell with delve is paid for.
#[derive(Clone, Copy)]
pub(in crate::casting) struct Split<L: Layout> {
    /// The cards not picked for delve yet, whether or not delve may still pick them.
    pub(in crate::casting) cards: Bitboard<L::Slot>,
    /// Those picked for delve, which stay in the graveyard until the last is picked.
    pub(in crate::casting) picked: Bitboard<L::Slot>,
    /// Those of `cards` that delve may still pick.
    pub(in crate::casting) later: Bitboard<L::Slot>,
    /// The most cards delve may still pick.
    pub(in crate::casting) most: u8,
    /// How many of `cards` delve and mana abilities may take together: the spell's other parts need
    /// the rest. It is read only in a game with a mana ability that takes such cards.
    pub(in crate::casting) room: u8,
}

/// The cards that do the same for a payment, those delve can no longer pick first.
struct Alike<L: Layout> {
    /// The card's definition, where its own mana ability exiles it.
    makes: Option<crate::query::DefinitionKey<L::Card>>,
    /// The mana abilities of other objects whose cost may take it, a bit for each.
    outlets: u64,
    /// Its mana value, where one of those asks for it.
    value: u64,
    slots: Vec<L::Slot>,
}

impl<L: Layout> Split<L> {
    /// The split of `cards`, those delve could exile, before any is picked, where delve may exile up
    /// to `most` of them.
    pub(in crate::casting) fn before_picks(cards: Bitboard<L::Slot>, most: u8) -> Self {
        Self {
            cards,
            picked: Bitboard::EMPTY,
            later: cards,
            most,
            room: most,
        }
    }

    /// The same split once delve has picked `slot` too. [`Split::later`] and [`Split::most`] already
    /// say what it may pick after that.
    pub(in crate::casting) fn picking(mut self, slot: L::Slot) -> Self {
        self.cards.remove(slot);
        self.picked.insert(slot);
        self.room = self.room.saturating_sub(1);
        self
    }

    /// Whether `pays` says so for some split of the cards: it is given how many more cards delve
    /// exiles and the cards that no mana ability may take. Delve always exiles as many as it can of
    /// those not left for mana abilities, since each only takes one mana off the cost.
    pub(in crate::casting) fn pays(
        self,
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        pays: &dyn Fn(u8, Bitboard<L::Slot>) -> bool,
    ) -> bool {
        let count = |cards| u8::try_from(s.unstacked(cards).count()).unwrap_or(u8::MAX);
        let most = self.most.min(count(self.later));
        if !t.can(Capability::CardOutlet) {
            return pays(most, Bitboard::EMPTY);
        }
        let all = self.cards | self.picked;
        if pays(most.min(self.room), all) {
            return true;
        }
        let alike = self.alike(s, t, player);
        let usable = (alike.iter().flat_map(|a| a.slots.iter().copied()))
            .fold(Bitboard::EMPTY, |all, slot| all | Bitboard::single(slot));
        // Each card used both ways pays at least as much as each used one way.
        if usable.is_empty() || !pays(most.min(self.room), all & !usable) {
            return false;
        }
        let mut tries = TRIES;
        let largest = count(usable).min(self.room);
        (1..=largest).any(|left| {
            each_set(
                &alike,
                left.into(),
                Bitboard::EMPTY,
                &mut tries,
                &mut |free| {
                    let most = self.most.min(count(self.later & !free));
                    pays(most.min(self.room - left), all & !free)
                },
            )
        })
    }

    /// The cards that a mana ability could take, those that do the same for it together, in the
    /// order of the graveyard and never of the slots, which the game's randomness chose.
    fn alike(self, s: &State<L>, t: &GameTable, player: Seat) -> Vec<Alike<L>> {
        let outlets: Vec<Outlet<L>> = mana::outlets(s, t, player, self.picked)
            .into_iter()
            .filter(|o| o.chosen.zone == Zone::Graveyard)
            .take(64)
            .collect();
        let mut all: Vec<Alike<L>> = Vec::new();
        for late in [false, true] {
            for &slot in s.graveyard(player) {
                if !self.cards.contains(slot) || self.later.contains(slot) != late {
                    continue;
                }
                let takes = |o: &Outlet<L>| o.fodder.contains(slot);
                let bits = (outlets.iter().enumerate())
                    .filter(|(_, o)| takes(o))
                    .fold(0, |bits, (i, _)| bits | 1 << i);
                let makes = mana::makes_mana_in_graveyard(s, t, player, slot)
                    .then(|| s.definition(slot).key());
                if bits == 0 && makes.is_none() {
                    continue;
                }
                let reads = |o: &Outlet<L>| {
                    takes(o) && (o.evidence().is_some() || o.value(s, t, slot) != 0)
                };
                let value = if outlets.iter().any(reads) {
                    s.mana_value(t, slot)
                } else {
                    0
                };
                let same =
                    |a: &&mut Alike<L>| (a.makes, a.outlets, a.value) == (makes, bits, value);
                match all.iter_mut().find(same) {
                    Some(alike) => alike.slots.push(slot),
                    None => all.push(Alike {
                        makes,
                        outlets: bits,
                        value,
                        slots: vec![slot],
                    }),
                }
            }
        }
        all
    }
}

/// Whether `pays` says so for `free` with some `left` cards of `alike`, of which the first of each
/// kind are taken, until `tries` sets were tried.
fn each_set<L: Layout>(
    alike: &[Alike<L>],
    left: usize,
    free: Bitboard<L::Slot>,
    tries: &mut u32,
    pays: &mut dyn FnMut(Bitboard<L::Slot>) -> bool,
) -> bool {
    let Some((first, rest)) = alike.split_first() else {
        if *tries == 0 {
            return false;
        }
        *tries -= 1;
        return pays(free);
    };
    let others: usize = rest.iter().map(|a| a.slots.len()).sum();
    let mut free = free;
    for taken in 0..=left.min(first.slots.len()) {
        if taken > 0 {
            free.insert(first.slots[taken - 1]);
        }
        if left - taken <= others && each_set(rest, left - taken, free, tries, pays) {
            return true;
        }
    }
    false
}
