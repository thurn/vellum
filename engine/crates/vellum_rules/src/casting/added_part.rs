//! Paying what another permanent adds to the cost of an activated ability or a spell
//! ([`crate::continuous::ability_cost_part`]): "Activated abilities of nontoken Rebels cost an
//! additional 'Sacrifice a land' to activate."
//!
//! Implements: none. Pays a part of the total cost that `casting` declares (CR 601.2f, CR 601.2h).
//!
//! The parts are counted as the activation begins, and the casting keeps their number
//! ([`Casting::added_parts`]), so a permanent that leaves while the mana is paid changes nothing. A
//! spell's are counted as its total cost is found, and the spell remembers their number
//! ([`State::parts_added_to_spell`]). They
//! are paid after the mana, since a land may be tapped for that mana first (see CR 601.2g), and before
//! the parts that take the ability's own permanents. The player picks the permanents one at a time and
//! all of them are sacrificed together. The questions are asked while the action runs
//! ([`crate::replacement::answer`]), as those of a mana ability that taps permanents are.

use vellum_kernel::reference::Permanent;

use crate::bitboard::Bitboard;
use crate::card::{Ability, Castings, Chosen, CostAction, CostPart, Face, Measure, Prompt, Words};
use crate::combat::attack_parts::matched;
use crate::continuous::ability_cost_part::{added, added_to_spell, of_any, of_any_spell, possible};
use crate::decision::{Decision, DecisionKind};
use crate::engine::collapse;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::answer;
use crate::replacement::event::Sink;
use crate::state::{Casting, StackEntry, State, Zone};
use crate::table::GameTable;
use crate::zones::tokens::answered;
use vellum_kernel::UnsignedNumber as _;

use super::parts;

/// What an activation or a cast owes beside its own cost, and the permanents that its own cost takes.
#[derive(Clone)]
pub(crate) struct Owed<L: Layout> {
    player: Seat,
    source: L::Slot,
    /// Whether the ability's own cost takes its source off the battlefield.
    source_leaves: bool,
    /// What may pay each permanent owed.
    added: Vec<&'static Chosen>,
    /// The parts of the ability's or spell's own cost that take other permanents off the battlefield.
    own: Vec<(CostAction, &'static Chosen)>,
    /// The X announced for a spell, which a part of its own cost may take permanents for.
    x: u64,
}

impl<L: Layout> Owed<L> {
    /// What activating `ability` of the object in `source` owes `player` now, or `None` for nothing.
    /// One test in a game whose cards add nothing.
    #[inline]
    pub(crate) fn of(
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        source: L::Slot,
        ability: &Ability,
    ) -> Option<Box<Self>> {
        if possible(t) {
            Self::found(
                player,
                source,
                ability,
                added(s, t, player, source, ability),
            )
        } else {
            None
        }
    }

    /// What the ability `entry` that the casting `c` activates still owes, as it was counted when its
    /// activation began.
    #[inline]
    pub(super) fn of_entry(
        s: &State<L>,
        t: &GameTable,
        entry: &StackEntry<L>,
        c: &Casting<L>,
    ) -> Option<Box<Self>> {
        let count = usize::from(c.added_parts());
        if count == 0 {
            return None;
        }
        let ability = entry.ability_in(t)?;
        let source = entry.source()?;
        let mut owed = if s.is_current(source) {
            added(s, t, c.player, source.slot, ability)
        } else {
            Vec::new()
        };
        let more = owed.last().copied().or_else(|| of_any(t))?;
        owed.resize(count, more);
        Self::found(c.player, source.slot, ability, owed)
    }

    #[cold]
    #[inline(never)]
    fn found(
        player: Seat,
        source: L::Slot,
        ability: &Ability,
        owed: Vec<&'static Chosen>,
    ) -> Option<Box<Self>> {
        if owed.is_empty() {
            return None;
        }
        let cost = ability.cost();
        let own = (cost.parts().iter()).filter_map(|part| {
            if let CostPart::Chosen(
                action @ (CostAction::Sacrifice | CostAction::Exile | CostAction::ReturnToHand),
                chosen,
            ) = part
                && chosen.zone == Zone::Battlefield
            {
                Some((*action, chosen))
            } else {
                None
            }
        });
        Some(Box::new(Self {
            player,
            source,
            // Each is asked by name, so that `Cost::does` stays a test of one bit where it is inlined.
            source_leaves: cost.does(CostAction::Sacrifice)
                || cost.does(CostAction::Exile)
                || cost.does(CostAction::ReturnToHand)
                || cost.does(CostAction::Bottom),
            added: owed,
            own: own.collect(),
            x: 0,
        }))
    }

    /// What casting the card in `slot` as `face` with the options `costs` owes `player` beside its
    /// own cost, or `None` for nothing. Once the total cost of the spell is locked in, it is as many
    /// permanents as were counted then ([`lock_in`]).
    #[inline]
    pub(super) fn of_spell(
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        slot: L::Slot,
        face: &'static Face,
        costs: Castings,
    ) -> Option<Box<Self>> {
        if possible(t) {
            Self::found_for_spell(s, t, player, slot, face, costs)
        } else {
            None
        }
    }

    #[cold]
    #[inline(never)]
    fn found_for_spell(
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        slot: L::Slot,
        face: &'static Face,
        costs: Castings,
    ) -> Option<Box<Self>> {
        let mut added = added_to_spell(s, t, player, face);
        let locked = s.parts_added_to_spell(slot);
        if locked > 0 {
            let more = added.last().copied().or_else(|| of_any_spell(t))?;
            added.resize(locked.into(), more);
        }
        if added.is_empty() {
            return None;
        }
        let own = super::splice::cost_parts(s, t, slot, face, costs)
            .filter_map(|part| {
                if let CostPart::Chosen(
                    action @ (CostAction::Sacrifice | CostAction::Exile | CostAction::ReturnToHand),
                    chosen,
                ) = part
                    && chosen.zone == Zone::Battlefield
                {
                    Some((*action, chosen))
                } else {
                    None
                }
            })
            .collect();
        Some(Box::new(Self {
            player,
            source: slot,
            source_leaves: false,
            added,
            own,
            x: s.stack()
                .last()
                .filter(|entry| entry.spell().is_some_and(|spell| spell.slot == slot))
                .map_or(0, |entry| entry.x.to_u64()),
        }))
    }

    /// The same with `x` as the X announced for the spell.
    pub(super) fn with_x(&self, x: u64) -> Box<Self> {
        Box::new(Self { x, ..self.clone() })
    }

    /// How many permanents are owed.
    pub(super) fn count(&self) -> u8 {
        u8::try_from(self.added.len()).unwrap_or(u8::MAX)
    }

    /// Whether mana abilities that only tap permanents change nothing about what can pay.
    pub(super) fn survives_taps(&self) -> bool {
        !self
            .added
            .iter()
            .any(|chosen| chosen.filter.reads_tapped_or_size())
    }

    /// The permanents that `action` may take for `chosen`.
    fn able(
        &self,
        s: &State<L>,
        t: &GameTable,
        action: CostAction,
        chosen: &Chosen,
    ) -> Bitboard<L::Slot> {
        let words = Words::NONE;
        let (player, source) = (self.player, self.source);
        let mut able = parts::candidates_through(s, t, player, source, action, chosen, words);
        if self.source_leaves {
            able.remove(source);
        }
        able
    }

    /// Whether the player can sacrifice what is owed beside the permanents that the ability's own cost
    /// takes (see [CR 118.3]): "A player can't pay a cost without having the necessary resources to pay
    /// it fully."
    ///
    /// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
    #[cold]
    #[inline(never)]
    pub(crate) fn payable(&self, s: &State<L>, t: &GameTable) -> bool {
        self.payable_after(s, t, &[])
    }

    /// [`Owed::payable`] once the permanents of `picked` are chosen to pay for what is owed.
    fn payable_after(&self, s: &State<L>, t: &GameTable, picked: &[L::Slot]) -> bool {
        let owed: Vec<_> = (self.added.iter())
            .map(|chosen| self.able(s, t, CostAction::Sacrifice, chosen))
            .collect();
        let Some(paid) = matched(picked.len(), owed.len(), &|pick, one| {
            owed[one].contains(picked[pick])
        }) else {
            return false;
        };
        let left = owed.iter().zip(&paid).filter(|(_, paid)| paid.is_none());
        let mut rows: Vec<_> = left.map(|(&able, _)| able).collect();
        for (action, chosen) in &self.own {
            let least = if let Measure::Count(n) | Measure::AtLeast(n) = chosen.measure {
                usize::from(n)
            } else if chosen.measure == Measure::ExactlyX {
                usize::try_from(self.x).unwrap_or(usize::MAX)
            } else {
                0
            };
            // More than the permanents there are is as unpayable as one more.
            let least = least.min(s.battlefield().len() + 1);
            let able = self.able(s, t, *action, chosen);
            rows.extend(std::iter::repeat_n(able, least));
        }
        let permanents: Vec<L::Slot> = (s.battlefield().iter())
            .flat_map(|&slot| {
                let taken = picked.iter().filter(|&&other| other == slot).count();
                let tokens = usize::try_from(s.multiplicity(slot)).unwrap_or(usize::MAX);
                std::iter::repeat_n(slot, tokens.saturating_sub(taken).min(rows.len()))
            })
            .collect();
        matched(rows.len(), permanents.len(), &|row, column| {
            rows[row].contains(permanents[column])
        })
        .is_some()
    }

    /// Asks for each permanent owed, those that leave the rest of the cost payable. Of a stack of
    /// tokens, one is named for each picked.
    fn pick(
        &self,
        s: &mut State<L>,
        t: &GameTable,
        sink: &mut Sink<L>,
    ) -> Result<Vec<L::Slot>, Full> {
        let all = (self.added.iter()).fold(Bitboard::EMPTY, |all, chosen| {
            all | self.able(s, t, CostAction::Sacrifice, chosen)
        });
        let mut picked: Vec<L::Slot> = Vec::new();
        while picked.len() < self.added.len() {
            let next = all.filter(|slot| {
                let taken = picked.iter().filter(|&&other| other == slot).count() as u64;
                let mut with = picked.clone();
                with.push(slot);
                taken < s.multiplicity(slot) && self.payable_after(s, t, &with)
            });
            // A mana ability may have taken the last of them, whose activation was offered all the same.
            if next.is_empty() {
                break;
            }
            let left = u16::try_from(self.added.len() - picked.len()).unwrap_or(u16::MAX);
            let purpose = parts::purpose(CostAction::Sacrifice, self.added[0]);
            let d = Decision::objects(
                self.player,
                DecisionKind::ChooseObject,
                collapse(s, next),
                Prompt::new(purpose).most(left),
            )
            .about(Bitboard::single(self.source));
            let choice = answer(s, sink, &d)?;
            let slot = answered::object(s, sink, &d, choice)?;
            picked.push(slot.expect("a permanent to sacrifice"));
        }
        Ok(picked)
    }
}

/// Sacrifices the permanents of `picked` together, one token for each time a stack is named.
fn sacrifice<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    owed: &Owed<L>,
    picked: &[L::Slot],
) -> Result<(), Full> {
    let objects: Bitboard<L::Slot> = picked.iter().copied().collect();
    if objects.is_empty() {
        return Ok(());
    }
    parts::pay_with_all(
        s,
        t,
        sink,
        CostAction::Sacrifice,
        owed.added[0],
        owed.player,
        objects,
    )
}

/// The casting `c`, an activation of `ability` of the object in `source`, with what other permanents
/// add once the cost asks for the mana cost of `card`, whose symbols are then symbols of the
/// activation cost.
pub(super) fn with_paid_card<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    source: L::Slot,
    ability: &Ability,
    card: L::Slot,
) -> Casting<L> {
    let mut c = *c;
    if possible(t) {
        let asking = ability.with_paid_card_mana(super::own_mana_cost::of_card(s, t, card));
        let owed = Owed::of(s, t, c.player, source, &asking);
        c.set_added_parts(owed.map_or(0, |owed| owed.count()));
    }
    c
}

/// Has the spell on top of the stack remember how many permanents are added to its cost, as its total
/// cost is locked in (see [CR 601.2f]): "If effects would change the total cost after this time, they
/// have no effect."
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
#[inline]
pub(super) fn lock_in<L: Layout>(s: &mut State<L>, t: &GameTable) -> Result<(), Full> {
    if possible(t) {
        lock_in_spell(s, t)
    } else {
        Ok(())
    }
}

#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
fn lock_in_spell<L: Layout>(s: &mut State<L>, t: &GameTable) -> Result<(), Full> {
    let entry = super::steps::top(s);
    let Some(spell) = entry.spell() else {
        return Ok(());
    };
    let face = t.def(entry.card()).face(entry.face());
    let owed = Owed::of_spell(s, t, entry.controller(), spell.slot, face, entry.costs());
    match owed {
        Some(owed) if s.parts_added_to_spell(spell.slot) == 0 => {
            s.lock_added_parts(spell.slot, owed.count())
        }
        _ => Ok(()),
    }
}

/// Pays what is added to the cost of the spell on top of the stack, once its mana is paid.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
pub(super) fn pay_for_spell<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    let entry = super::steps::top(s);
    let Some(spell) = entry.spell() else {
        return Ok(());
    };
    let face = t.def(entry.card()).face(entry.face());
    let owed = Owed::of_spell(s, t, entry.controller(), spell.slot, face, entry.costs());
    let Some(owed) = owed else {
        return Ok(());
    };
    let picked = owed.pick(s, t, sink)?;
    sacrifice(s, t, sink, &owed, &picked)
}

/// Pays what is added to the cost of the ability on top of the stack, once its mana is paid.
#[cold]
#[inline(never)]
pub(super) fn pay<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: &Casting<L>,
) -> Result<(), Full> {
    let Some(owed) = Owed::of_entry(s, t, super::steps::top(s), c) else {
        return Ok(());
    };
    let picked = owed.pick(s, t, sink)?;
    if picked.contains(&owed.source) {
        parts::keep_watched_source(s, t, sink)?;
    }
    sacrifice(s, t, sink, &owed, &picked)
}

/// Activates a mana ability but for what is added to its cost ([`around_mana`]).
type Activate<'a, L> = &'a mut dyn FnMut(&mut State<L>, &mut Sink<L>) -> Result<(), Full>;

/// Pays what is added to the cost of the mana ability `printed` of `permanent`, which `player`
/// activates at priority, around the rest of it, `activate`. The source may be one of the permanents
/// sacrificed. It goes last then, once it has made its mana and nobody could do anything between
/// (see CR 605.3b).
#[cold]
#[inline(never)]
pub(crate) fn around_mana<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    owed: &Owed<L>,
    activate: Activate<'_, L>,
) -> Result<(), Full> {
    let mut picked = owed.pick(s, t, sink)?;
    let before = picked.len();
    picked.retain(|&slot| slot != permanent.slot());
    sacrifice(s, t, sink, owed, &picked)?;
    activate(s, sink)?;
    if picked.len() < before
        && let Some(itself) = s.permanent(permanent.into())
    {
        sacrifice(s, t, sink, owed, &[itself.slot()])?;
    }
    Ok(())
}
