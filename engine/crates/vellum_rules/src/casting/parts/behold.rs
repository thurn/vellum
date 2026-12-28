//! Beholding ([`CostPart::Behold`]): one card in the player's hand or permanent they control,
//! picked from both together. A card is revealed and stays in the hand; a permanent is only
//! chosen, and nothing happens to it. "Behold an Elf and exile it" ([`CostPart::BeholdAndExile`]) then
//! exiles that same object, as one payment.
//!
//! Implements: CR 701.4
//!
//! [CR 701.4a](https://yawgatog.com/resources/magic-rules/#R7014a): "“Behold a [quality]” means
//! “Reveal a [quality] card from your hand or choose a [quality] permanent you control on the
//! battlefield.”"
//!
//! The quality is tested here and never again, so "if a Dragon was beheld" asks only whether the
//! cost was paid ([`vellum_card::Condition::Paid`]).

use crate::bitboard::Bitboard;
use crate::card::{Chosen, CostAction, CostPart, Filter, Measure, Prompt, Purpose, Words};
use crate::decision::{Candidates, Decision, DecisionKind};
use crate::engine::collapse;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::{Event, Sink};
use crate::state::{CastStep, Casting, Pending, StackEntry, StackItem, State, Zone};
use crate::table::{Capability, GameTable};
use vellum_kernel::UnsignedNumber as _;

use super::super::delve::link_exiled;
use super::eligibility::candidates_through;
use super::moving::{CostPartRef, Payment, collect_parts, ordered_parts};
use super::{Paid, itself, part_paid, step, top};

/// The quality the casting `c`, at [`CastStep::Objects`], beholds, if that is the part it pays:
/// one test of the table in a game whose spells need no permanent to cast
/// ([`CostPart::requires_permanent`]).
#[inline]
pub(super) fn quality<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
) -> Option<&'static Filter> {
    if t.can(Capability::UsesPermanentToCast) {
        quality_paid(s, t, entry, c)
    } else {
        None
    }
}

#[cold]
#[inline(never)]
fn quality_paid<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
) -> Option<&'static Filter> {
    if let Some(Paid::Part(CostPart::Behold(quality) | CostPart::BeholdAndExile(quality))) =
        part_paid(s, t, entry, c, step(c).part)
    {
        Some(quality)
    } else {
        None
    }
}

/// Whether the part the casting `c` is paying exiles the object it beholds.
fn exiles<L: Layout>(s: &State<L>, t: &GameTable, entry: &StackEntry<L>, c: &Casting<L>) -> bool {
    matches!(
        part_paid(s, t, entry, c, step(c).part),
        Some(Paid::Part(CostPart::BeholdAndExile(_)))
    )
}

/// Whether the object that the caster beholds now is exiled as they do, so that a policy gives up
/// the one worth least.
pub fn exiles_what_is_beheld<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    matches!(s.pending(), Pending::Casting(c)
        if matches!(c.step, CastStep::Objects(_)) && exiles(s, t, top(s), c))
}

/// The quality the caster is beholding now and the words it is read through, for its prompt.
pub fn quality_being_beheld<L: Layout>(
    s: &State<L>,
    t: &GameTable,
) -> Option<(&'static Filter, Words)> {
    let Pending::Casting(c) = s.pending() else {
        return None;
    };
    if !matches!(c.step, CastStep::Objects(_)) {
        return None;
    }
    let entry = top(s);
    quality(s, t, entry, c).map(|quality| (quality, s.entry_words(entry)))
}

/// The objects `player` may behold: the cards in their hand and the permanents they control
/// with the quality, never `itself`, the card whose cost it is.
fn candidates<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    itself: L::Slot,
    quality: &Filter,
    words: Words,
) -> Bitboard<L::Slot> {
    let within = |zone| {
        let chosen = Chosen {
            zone,
            filter: *quality,
            other: true,
            measure: Measure::Count(1),
        };
        candidates_through(s, t, player, itself, CostAction::Reveal, &chosen, words)
    };
    within(Zone::Hand) | within(Zone::Battlefield)
}

/// Whether `player` has an object to behold (see CR 118.3).
pub(crate) fn payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    itself: L::Slot,
    quality: &Filter,
    words: Words,
) -> bool {
    !candidates(s, t, player, itself, quality, words).is_empty()
}

/// The question of which object to behold.
pub(super) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    quality: &Filter,
) -> Result<Decision<L>, Full> {
    let entry = top(s);
    let mut able = candidates(s, t, c.player, itself(entry), quality, s.entry_words(entry));
    if exiles(s, t, entry, c) {
        able = leaving_the_rest(s, t, c, able)?;
    }
    Ok(Decision {
        player: c.player,
        decider: c.player,
        kind: DecisionKind::ChooseObject,
        candidates: Candidates::Objects(collapse(s, able)),
        prompt: Prompt::new(Purpose::Behold).most(1),
        about: Bitboard::EMPTY,
        filter: None,
    })
}

/// Those of `able` whose exile leaves the objects that the later parts of the spell's cost take
/// (see CR 601.2h). With no later part, all of them.
#[allow(clippy::disallowed_methods, reason = "the face being cast")]
fn leaving_the_rest<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    able: Bitboard<L::Slot>,
) -> Result<Bitboard<L::Slot>, Full> {
    let entry = top(s);
    let StackItem::Spell {
        card, face, costs, ..
    } = entry.item
    else {
        unreachable!("only a spell's cost exiles what it beholds");
    };
    let spell = itself(entry);
    let later = ordered_parts(s, t, spell, t.def(card).face(face), costs)
        .skip(usize::from(step(c).part) + 1);
    let later = collect_parts(s, spell, later)?;
    let tail = later.as_slice();
    if tail.is_empty() {
        return Ok(able);
    }
    let payment = Payment {
        t,
        player: c.player,
        spell,
        x: entry.x.to_u8_saturating(),
    };
    let mut leaving = Bitboard::EMPTY;
    for &slot in s.in_game_order(t, able)?.as_slice() {
        if payment.finishes_without(s, slot, tail)? {
            leaving.insert(slot);
        }
    }
    Ok(leaving)
}

impl<L: Layout> Payment<'_, L> {
    /// Whether the player can behold and exile an object with the `quality` and then pay the parts
    /// of `tail`, which need objects of their own.
    pub(super) fn can_behold_and_exile(
        &self,
        s: &State<L>,
        quality: &Filter,
        tail: &[CostPartRef],
    ) -> Result<bool, Full> {
        let words = s.words_as_spell(self.spell);
        let able = candidates(s, self.t, self.player, self.spell, quality, words);
        if tail.is_empty() {
            return Ok(!able.is_empty());
        }
        for &slot in s.in_game_order(self.t, able)?.as_slice() {
            if self.finishes_without(s, slot, tail)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Whether the parts of `tail` can be paid once the object in `slot` is exiled, tried on a
    /// scratch state so that replacement effects do what they will in the real payment.
    fn finishes_without(
        &self,
        s: &State<L>,
        slot: L::Slot,
        tail: &[CostPartRef],
    ) -> Result<bool, Full> {
        let mut paid = s.clone();
        crate::coverage::without_recording(|| {
            // One token of a stack of them, as [`perform`] takes: the others may pay for `tail`.
            let one = crate::zones::tokens::stack::split_one(&mut paid, &mut Sink::off(), slot)?;
            exile(&mut paid, self.t, &mut Sink::off(), self.player, one)
        })?;
        self.can_finish(&paid, tail)
    }
}

/// Exiles the object in `slot`, a card in the hand of `player` or a permanent they control, to pay
/// for a spell.
fn exile<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    slot: L::Slot,
) -> Result<(), Full> {
    let chosen = Chosen {
        zone: s.object(slot).zone(),
        filter: Filter::Any,
        other: true,
        measure: Measure::Count(1),
    };
    let object = Bitboard::single(slot);
    super::pay_with_all(s, t, sink, CostAction::Exile, &chosen, player, object)
}

/// Beholds the object chosen, exiles it where the part says so, and goes on with the cost's other
/// parts. No player gets priority between the two. What was exiled is linked to the spell
/// ([`link_exiled`]), so a copy of the spell, another object, has no such card (see CR 607.2q).
pub(super) fn perform<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: Casting<L>,
    object: Option<L::Slot>,
) -> Result<(), Full> {
    let mut slot = object.expect("an object to behold");
    let exiled = exiles(s, t, top(s), &c);
    if exiled && s.object(slot).zone() == Zone::Battlefield {
        // One token of a stack of them.
        slot = crate::zones::tokens::stack::split_one(s, sink, slot)?;
    }
    if s.object(slot).zone() == Zone::Hand {
        s.reveal(sink, c.player, slot);
    } else if sink.records() {
        // Nothing happens to a permanent, so only this tells the other player which it was.
        sink.note(Event::PermanentAffected {
            object: s.object_ref(slot),
            controller: c.player,
            source_controller: c.player,
            impact: None,
        });
    }
    if exiled {
        exile(s, t, sink, c.player, slot)?;
        link_exiled(s, t, sink, Bitboard::single(slot))?;
    }
    let next = step(&c).part + 1;
    super::pay(s, t, sink, c, next)
}
