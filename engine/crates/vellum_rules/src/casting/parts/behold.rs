//! Beholding ([`CostPart::Behold`]): one card in the player's hand or permanent they control,
//! picked from both together, or several of them ([`CostPart::BeholdMany`]). A card is revealed and stays in the hand; a permanent is only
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
use crate::decision::{Candidates, Decision, DecisionKind, Opt};
use crate::engine::collapse;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::catalog;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::{Event, Sink};
use crate::state::{CastStep, Casting, Memo, Pending, StackEntry, StackItem, State, Zone};
use crate::table::{Capability, GameTable};
use vellum_card::{Beheld, ChosenKind};
use vellum_kernel::UnsignedNumber as _;
use vellum_kernel::chosen::{self, ChosenValue};
use vellum_kernel::filter::creature_types;
use vellum_kernel::subtypes::GameSubtypes;

use super::super::delve::link_exiled;
use super::eligibility::candidates_through;
use super::moving::{CostPartRef, Payment, collect_parts, ordered_parts};
use super::{Paid, itself, part_paid, step, top};

/// What the casting `c`, at [`CastStep::Objects`], beholds, if that is the part it pays: one test
/// of the table in a game whose spells need no permanent to cast
/// ([`CostPart::requires_permanent`]).
#[inline]
pub(super) fn being_beheld<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
) -> Option<Beheld> {
    if t.can(Capability::UsesPermanentToCast) {
        beheld_paid(s, t, entry, c)
    } else {
        None
    }
}

#[cold]
#[inline(never)]
fn beheld_paid<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
) -> Option<Beheld> {
    if let Some(Paid::Part(part)) = part_paid(s, t, entry, c, step(c).part) {
        part.beheld()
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

/// What the caster is choosing objects to behold for now and the words it is read through, for its
/// prompt. None while they name the creature type.
pub fn beheld_now<L: Layout>(s: &State<L>, t: &GameTable) -> Option<(Beheld, Words)> {
    let Pending::Casting(c) = s.pending() else {
        return None;
    };
    if !matches!(c.step, CastStep::Objects(_)) {
        return None;
    }
    let entry = top(s);
    let beheld = being_beheld(s, t, entry, c)?;
    (!asks_type(s, entry, &beheld)).then(|| (beheld, s.entry_words(entry)))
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

/// Whether `player` has as many objects to behold as `beheld` asks for, and where they name a
/// creature type, as many that share one (see CR 118.3). Each of a stack of tokens is an object of
/// its own.
fn payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    itself: L::Slot,
    beheld: &Beheld,
    words: Words,
) -> bool {
    let able = candidates(s, t, player, itself, beheld.quality, words);
    if beheld.choose_type {
        let typed = Typed::of(s, t, able);
        return chosen::numbers(t, TYPE).any(catalog::of_bytes(|n| typed.enough(n, beheld.count)));
    }
    s.each_token(able).count() >= u64::from(beheld.count)
}

/// [`payable`] for `part`, one that beholds.
pub(crate) fn part_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    itself: L::Slot,
    part: &CostPart,
    words: Words,
) -> bool {
    let beheld = part.beheld().expect("a part that beholds");
    payable(s, t, player, itself, &beheld, words)
}

/// The kind of value a payer names before they behold ([`Beheld::choose_type`]).
const TYPE: ChosenKind = ChosenKind::CreatureType;

/// The subtypes of some objects, and how many objects have each such set.
struct Typed(Vec<(GameSubtypes, u64)>);

impl Typed {
    fn of<L: Layout>(s: &State<L>, t: &GameTable, able: Bitboard<L::Slot>) -> Self {
        let mut typed = Vec::new();
        for slot in able.one_per_stack().sorted(|slot| slot) {
            typed.push((creature_types(s, t, slot), s.multiplicity(slot)));
        }
        Typed(typed)
    }

    /// Whether `count` of the objects have the creature type numbered `n`. One with changeling has
    /// each of them (see CR 702.73a).
    fn enough(&self, n: u8, count: u8) -> bool {
        let having = (self.0.iter()).filter(|(types, _)| types.has_creature_type(n));
        having.fold(0u64, |sum, &(_, many)| sum.saturating_add(many)) >= u64::from(count)
    }
}

/// Whether the caster of the spell `entry` has yet to name the creature type of what they behold.
fn asks_type<L: Layout>(s: &State<L>, entry: &StackEntry<L>, beheld: &Beheld) -> bool {
    beheld.choose_type && s.chosen_of(itself(entry), TYPE).is_none()
}

/// Which creature type to behold: one that enough of the objects have, in the hand and on the
/// battlefield together.
fn type_decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    beheld: &Beheld,
) -> Result<Decision<L>, Full> {
    let entry = top(s);
    let spell = itself(entry);
    let words = s.entry_words(entry);
    let typed = Typed::of(
        s,
        t,
        candidates(s, t, c.player, spell, beheld.quality, words),
    );
    catalog::decision_among(
        t,
        c.player,
        TYPE,
        Prompt::new(Purpose::CreatureType),
        Bitboard::single(spell),
        catalog::of_bytes(|n| typed.enough(n, beheld.count)),
    )
}

/// The question of which object to behold next, or first of which creature type all are.
pub(super) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    beheld: &Beheld,
) -> Result<Decision<L>, Full> {
    let entry = top(s);
    if asks_type(s, entry, beheld) {
        return type_decision(s, t, c, beheld);
    }
    let spell = itself(entry);
    let paying = step(c);
    // "You can't behold the same object more than once to pay this cost."
    let mut able =
        candidates(s, t, c.player, spell, beheld.quality, s.entry_words(entry)) & !paying.chosen;
    if beheld.choose_type
        && let Some(value) = s.chosen_of(spell, TYPE)
    {
        able = able.filter(|slot| creature_types(s, t, slot).has_creature_type(value.byte()));
    }
    if exiles(s, t, entry, c) {
        able = leaving_the_rest(s, t, c, able)?;
    }
    Ok(Decision {
        player: c.player,
        decider: c.player,
        kind: DecisionKind::ChooseObject,
        candidates: Candidates::Objects(collapse(s, able)),
        prompt: Prompt::new(Purpose::Behold).most(paying.left.into()),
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
    let face = t.def(card).face(face);
    let later = ordered_parts(s, t, spell, face, costs).skip(usize::from(step(c).part) + 1);
    let later = collect_parts(s, spell, later)?;
    let tail = later.as_slice();
    if tail.is_empty() {
        return Ok(able);
    }
    let payment = Payment {
        t,
        player: c.player,
        spell,
        face,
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
    /// Whether the player has the objects that `beheld` asks for ([`payable`]).
    pub(super) fn can_behold(&self, s: &State<L>, beheld: &Beheld) -> bool {
        let words = s.words_as_spell(self.spell);
        payable(s, self.t, self.player, self.spell, beheld, words)
    }

    /// Whether the player can behold and exile an object that `beheld` accepts and then pay the
    /// parts of `tail`, which need objects of their own.
    pub(super) fn can_behold_and_exile(
        &self,
        s: &State<L>,
        beheld: &Beheld,
        tail: &[CostPartRef],
    ) -> Result<bool, Full> {
        let words = s.words_as_spell(self.spell);
        let able = candidates(s, self.t, self.player, self.spell, beheld.quality, words);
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

/// Asks for the first of the objects that `part`, numbered `index`, beholds or chooses.
pub(super) fn ask<L: Layout>(s: &mut State<L>, c: Casting<L>, index: u8, part: &CostPart) {
    let count = part.beheld().map_or(1, |beheld| beheld.count);
    super::ask_for_objects(s, c, index, count);
}

/// Applies an answer to [`decision`]. The creature type named stays with the spell
/// ([`Memo::Chosen`]), which reads it as it resolves (see CR 607.2d). An object picked joins the
/// others, and once the last is picked all of them are beheld together ([`behold`]): no card is
/// shown before that.
pub(super) fn perform<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
    beheld: &Beheld,
    (option, object): (Option<Opt<L>>, Option<L::Slot>),
) -> Result<(), Full> {
    if asks_type(s, top(s), beheld) {
        let Some(Opt::Number(number)) = option else {
            unreachable!("a creature type");
        };
        let value =
            ChosenValue::of_number(TYPE, number.to_u16_saturating()).expect("a type offered");
        s.remember(itself(top(s)), Memo::Chosen(value))?;
        // "Choose a creature type" beholds nothing ([`CostPart::choose_kind`]).
        if beheld.count == 0 {
            let next = step(&c).part + 1;
            return super::pay(s, t, sink, c, next);
        }
        s.ask(Pending::Casting(c));
        return Ok(());
    }
    let mut slot = object.expect("an object to behold");
    if s.object(slot).zone() == Zone::Battlefield && (beheld.count > 1 || exiles(s, t, top(s), &c))
    {
        // One token of a stack of them.
        slot = crate::zones::tokens::stack::split_one(s, sink, slot)?;
    }
    let mut paying = step(&c);
    paying.chosen.insert(slot);
    paying.left -= 1;
    c.step = CastStep::Objects(paying);
    if paying.left > 0 {
        s.ask(Pending::Casting(c));
        return Ok(());
    }
    behold(s, t, sink, c, paying.chosen)
}

/// Beholds the objects chosen, exiles the one of a part that says so, and goes on with the cost's
/// other parts. No player gets priority between them. What was exiled is linked to the spell
/// ([`link_exiled`]), so a copy of the spell, another object, has no such card (see CR 607.2q).
fn behold<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: Casting<L>,
    chosen: Bitboard<L::Slot>,
) -> Result<(), Full> {
    for &slot in s.in_game_order(t, chosen)?.as_slice() {
        if s.object(slot).zone() == Zone::Hand {
            s.reveal(sink, c.player, slot);
        } else if sink.records() {
            // Nothing happens to a permanent, so only this tells the other players which it was.
            sink.note(Event::PermanentAffected {
                object: s.object_ref(slot),
                controller: c.player,
                source_controller: c.player,
                impact: None,
            });
        }
    }
    if exiles(s, t, top(s), &c) {
        let slot = chosen
            .one_per_stack()
            .sole()
            .expect("one object beheld and exiled");
        exile(s, t, sink, c.player, slot)?;
        link_exiled(s, t, sink, chosen)?;
    }
    let next = step(&c).part + 1;
    super::pay(s, t, sink, c, next)
}
