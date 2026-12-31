//! A cost part paid with one or more permanents whose total mana value is exactly the X
//! announced for the ability ([`Measure::TotalManaValueX`](vellum_card::Measure::TotalManaValueX)),
//! as "Exile one or more other artifacts you control with total mana value X" is.
//!
//! Implements: none. Finds the sums and picks the objects of a part the parent module pays.
//!
//! X is announced first (see CR 601.2b), so it is offered only where some set of the objects
//! comes to it, and an object only while the rest can still make up what is left. The objects
//! are chosen as the cost is paid (see CR 601.2h).

use crate::bitboard::Bitboard;
use crate::decision::{Candidates, OPTIONS, Opt};
use crate::engine::collapse;
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::replacement::event::Sink;
use crate::state::{CastStep, Casting, Pending, State};
use crate::table::GameTable;
use vellum_kernel::UnsignedNumber as _;

use super::{candidates_through, itself, part_being_paid, pay, pay_with_all, step, top};

/// The totals that sets of objects come to, a bit for each from 0 to 255. A greater X is never
/// offered: [`PayingObjects`](crate::state::PayingObjects) counts what is left in eight bits.
#[derive(Clone, Copy)]
struct Sums([u64; 4]);

impl Sums {
    /// Of no objects.
    const NONE: Sums = Sums([1, 0, 0, 0]);
    const MOST: u64 = 255;

    fn has(self, total: u64) -> bool {
        total <= Self::MOST
            && usize::try_from(total / 64).is_ok_and(|word| self.0[word] >> (total % 64) & 1 != 0)
    }

    /// Every total here, and each with up to `times` more objects of this mana value.
    fn with(mut self, value: u64, times: u64) -> Sums {
        if value == 0 || value > Self::MOST {
            return self;
        }
        for _ in 0..times.min(Self::MOST / value) {
            let before = self.0;
            for total in (value..=Self::MOST).rev() {
                if self.has(total - value) {
                    self.add(total);
                }
            }
            if self.0 == before {
                break;
            }
        }
        self
    }

    fn add(&mut self, total: u64) {
        if let Ok(word) = usize::try_from(total / 64) {
            self.0[word] |= 1 << (total % 64);
        }
    }

    /// What the sets of `objects` come to, a stack of tokens counted as that many objects.
    fn of<L: Layout>(s: &State<L>, t: &GameTable, objects: Bitboard<L::Slot>) -> Sums {
        s.each_token(objects)
            .fold(Sums::NONE, |sums, slot, tokens| {
                sums.with(s.mana_value(t, slot), tokens)
            })
    }
}

/// Every total that one or more of `objects` come to, least first: 0 only with an object of
/// mana value 0 among them.
#[cold]
#[inline(never)]
pub(in crate::casting) fn totals<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    objects: Bitboard<L::Slot>,
) -> Vec<u64> {
    let sums = Sums::of(s, t, objects);
    (0..=Sums::MOST)
        .filter(|&x| sums.has(x) && (x > 0 || objects.any(|slot| s.mana_value(t, slot) == 0)))
        .collect()
}

/// Whether one or more of `objects` come to exactly `x`.
#[cold]
#[inline(never)]
pub(in crate::casting) fn reaches<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    objects: Bitboard<L::Slot>,
    x: u64,
) -> bool {
    if x == 0 {
        return objects.any(|slot| s.mana_value(t, slot) == 0);
    }
    Sums::of(s, t, objects).has(x)
}

/// The mana value `picked` still lacks of the X announced.
fn lacking<L: Layout>(s: &State<L>, t: &GameTable, picked: Bitboard<L::Slot>) -> u64 {
    let have = s.each_token(picked).sum(|slot| s.mana_value(t, slot));
    top(s).x.to_u64().saturating_sub(have)
}

/// The answers of [`CastStep::Objects`] for the part being paid. Until the picked objects come to
/// X, an object of some mana value after which the others can make up the rest exactly. Then
/// [`Opt::Done`], first, so that a rollout, which takes the first answer, exiles no more than it
/// must, and any object of mana value 0, which "one or more" lets the player add. An X of 0
/// takes one of those before it can be done. Interchangeable objects are one answer.
#[cold]
#[inline(never)]
pub(super) fn answers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let entry = top(s);
    let (action, chosen) = part_being_paid(s, t, entry, c);
    let picked = step(c).chosen;
    let words = s.entry_words(entry);
    let able = candidates_through(s, t, c.player, itself(entry), action, chosen, words) & !picked;
    let left = lacking(s, t, picked);
    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
    if left == 0 && !picked.is_empty() {
        out.push(Opt::Done)?;
    }
    let offered = able.filter(|slot| {
        let value = s.mana_value(t, slot);
        if left == 0 || value == 0 || value > left {
            return left == 0 && value == 0;
        }
        let mut others = able;
        others.remove(slot);
        let rest = Sums::of(s, t, others).with(value, s.multiplicity(slot).saturating_sub(1));
        rest.has(left - value)
    });
    let offered = collapse(s, offered);
    Candidates::<L>::extend_options(&mut out, offered, |out, slot| out.push(Opt::Object(slot)))?;
    Ok(out)
}

/// Applies an answer to the part: an object is added to those chosen, and [`Opt::Done`], or a
/// pick after which nothing is left to choose, pays the part with all of them at once and turns
/// to the next part (see CR 601.2h).
#[cold]
#[inline(never)]
pub(super) fn perform<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
    option: Option<Opt<L>>,
) -> Result<(), Full> {
    let (action, chosen) = part_being_paid(s, t, top(s), &c);
    let mut paying = step(&c);
    if let Some(Opt::Object(slot)) = option {
        let slot = crate::zones::tokens::stack::split_one(s, sink, slot)?;
        paying.chosen.insert(slot);
        paying.left = super::step_count(lacking(s, t, paying.chosen))?;
        c.step = CastStep::Objects(paying);
        if answers(s, t, &c)?.as_slice() != [Opt::Done] {
            s.ask(Pending::Casting(c));
            return Ok(());
        }
    }
    pay_with_all(s, t, sink, action, chosen, c.player, paying.chosen)?;
    super::object_picks::link_paid(s, t, sink, action, paying.chosen)?;
    pay(s, t, sink, c, paying.part + 1)
}

/// What is left to pick for a part paid with objects of an exact total mana value.
#[derive(Clone, Debug)]
pub struct ExactTotal<L: Layout> {
    /// The mana value still to make up.
    pub left: u64,
    /// The objects that may still be picked, each with its mana value and how many it stands
    /// for, more than one for a stack of tokens.
    pub values: Vec<(L::Slot, u64, u64)>,
}

/// What is left to pick for the part being paid, for a prompt that takes several picks before
/// it answers. `None` where no such part is being paid.
#[must_use]
pub fn exact_total_being_paid<L: Layout>(s: &State<L>, t: &GameTable) -> Option<ExactTotal<L>> {
    let Pending::Casting(c) = s.pending() else {
        return None;
    };
    let (action, chosen, words) = super::super::costs::chosen_cost_being_paid(s, t)?;
    if chosen.measure != vellum_card::Measure::TotalManaValueX {
        return None;
    }
    let picked = step(c).chosen;
    let able = candidates_through(s, t, c.player, itself(top(s)), action, chosen, words) & !picked;
    let values = (able.one_per_stack().sorted(|slot| slot).into_iter())
        .map(|slot| (slot, s.mana_value(t, slot), s.multiplicity(slot)))
        .collect();
    Some(ExactTotal {
        left: lacking(s, t, picked),
        values,
    })
}

#[cfg(test)]
mod tests {
    use super::Sums;

    #[test]
    fn sums_are_those_of_some_set() {
        let sums = Sums::NONE.with(3, 1).with(5, 2).with(0, 9);
        let every: Vec<u64> = (0..=255).filter(|&x| sums.has(x)).collect();
        assert_eq!(every, [0, 3, 5, 8, 10, 13]);
    }

    #[test]
    fn a_stack_of_tokens_stops_at_the_most_that_is_counted() {
        let sums = Sums::NONE.with(100, u64::MAX).with(300, 1);
        let every: Vec<u64> = (0..=300).filter(|&x| sums.has(x)).collect();
        assert_eq!(every, [0, 100, 200]);
    }
}
