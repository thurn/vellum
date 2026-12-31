//! The creature type a spell's caster chooses for its targets, as "return X target creatures of the
//! creature type of your choice to their owner's hand" says: a target whose filter reads the
//! chosen creature type ([`vellum_card::Filter::Chosen`]) of a spell, which has no source that
//! chose one as it entered.
//!
//! The type is part of what each target must be, so it is chosen just before the targets (see
//! CR 601.2c), after the value of X. It is remembered on the spell ([`Memo::Chosen`]) and read
//! again as the spell resolves (see CR 608.2b). A copy of the spell keeps it (see CR 707.10).
//! Before it is chosen, a target is tested with the type that the most candidates have, so a spell
//! is offered, and an X is, just when some type has enough of them.
//!
//! Everything here is out of line and runs only in a game with a card that reads a chosen value.
//!
//! Implements: none. Applies the parent module's rules to one kind of restriction.

use vellum_card::{ChosenKind, TargetSpec};

use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose};
use crate::decision::Decision;
use crate::filter::Evaluate as _;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::catalog;
use crate::layout::Layout;
use vellum_kernel::chosen::ChosenValue;

use crate::state::{CastStep, Casting, Memo, ObjectRef, StackEntry, State};
use crate::table::{Capability, GameTable};

use super::super::steps::{target_spec, top};
use super::{Itself, costs, domain, printed_on, target_options};

/// The kind of value chosen: the definition check takes no other of a spell's targets.
const KIND: ChosenKind = ChosenKind::CreatureType;

/// Whether the targets of `spec`, a spell's, must have a creature type its caster chooses.
#[inline]
fn chooses(spec: &TargetSpec) -> bool {
    spec.filter.chosen_kind() == Some(KIND)
}

/// Marks a number that [`of_spell`] gives for a player, the seat below it. The number of a type is
/// at most 256.
const PLAYER: u16 = 0x200;

/// The value a filter reads as X for the type chosen for the targets of `spell`, on the stack or
/// as it last was there (see CR 608.2h), or a number that stands for the opponent who chose its
/// mode ([`player_of`]). 0 for none. No spell has both.
#[inline]
pub(crate) fn of_spell<L: Layout>(s: &State<L>, t: &GameTable, spell: Option<ObjectRef<L>>) -> u16 {
    if t.can(Capability::ReadsChosen) {
        spell.map_or(0, |spell| remembered(s, spell))
    } else {
        0
    }
}

#[cold]
#[inline(never)]
fn remembered<L: Layout>(s: &State<L>, spell: ObjectRef<L>) -> u16 {
    let value = if s.is_current(spell) {
        s.chosen(spell.slot)
    } else {
        s.departed_spell(spell).and_then(|row| {
            let chooser = row.announced.mode_chooser().map(ChosenValue::Player);
            chooser.or_else(|| row.announced.chosen_type())
        })
    };
    value.map_or(0, as_number)
}

fn as_number<L: Layout>(value: ChosenValue<L>) -> u16 {
    if let Some(player) = value.player() {
        return PLAYER | player as u16;
    }
    u16::try_from(value.x()).expect("one more than a byte")
}

/// The player that `chosen` stands for ([`of_spell`]), if it stands for one.
#[inline]
pub(super) fn player_of(chosen: u16) -> Option<Seat> {
    let seat = u8::try_from(chosen.checked_sub(PLAYER)?).ok()?;
    Seat::try_new(seat)
}

/// Has the spell copy in `copy` remember the type or the player `chosen` for the spell it copies
/// ([`of_spell`]; see [CR 707.10]): "A copy of a spell or ability copies both the characteristics of the spell or
/// ability and all decisions made for it".
///
/// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
#[inline]
pub(crate) fn copy<L: Layout>(s: &mut State<L>, chosen: u16, copy: L::Slot) -> Result<(), Full> {
    let player = player_of(chosen).map(ChosenValue::Player);
    match player.or_else(|| ChosenValue::of_x(KIND, u32::from(chosen))) {
        Some(value) => s.remember(copy, Memo::Chosen(value)),
        None => Ok(()),
    }
}

/// The number the filter of `spec`, a target of `itself`, reads as X for the chosen type: the type
/// tried or copied, the one its caster chose, or before that choice the one that the most
/// candidates have. 0, which no object passes, for an ability with no source.
#[cold]
#[inline(never)]
pub(super) fn as_x<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spec: &TargetSpec,
    you: Seat,
    itself: &Itself<L>,
) -> u64 {
    if itself.chosen != 0 {
        return itself.chosen.into();
    }
    let Some(spell) = itself.spell else {
        return 0;
    };
    if let Some(value) = s.chosen(spell) {
        return value.x().into();
    }
    let candidates = |n: &u64| of_type(s, t, spec, you, *itself, *n);
    // The first of the types with as many, so that the answer doesn't depend on their number.
    types(t).rev().max_by_key(candidates).unwrap_or(0)
}

/// Every creature type a player may choose, as a filter reads it.
fn types(t: &GameTable) -> impl DoubleEndedIterator<Item = u64> + use<> {
    let types: Vec<u64> = vellum_kernel::chosen::numbers(t, KIND)
        .map(|n| u64::from(n) + 1)
        .collect();
    types.into_iter()
}

/// How many objects of the type `chosen` the spec `spec` of the spell `itself` could target.
fn of_type<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spec: &TargetSpec,
    you: Seat,
    itself: Itself<L>,
    chosen: u64,
) -> u64 {
    let words = printed_on(s, itself, None);
    let objects = domain(s, t, spec, you, itself, None).objects;
    s.count_objects(
        objects.filter(|slot| (spec.filter).matches_wide(s, t, slot, you, &words, chosen)),
    )
}

/// Each type to try for the spell `itself`, where its caster has yet to choose one for a target of
/// `specs`: a cost that depends on the targets has to be payable with targets of one type.
#[cold]
#[inline(never)]
pub(super) fn to_try<'a, L: Layout>(
    s: &State<L>,
    t: &GameTable,
    mut specs: impl Iterator<Item = &'a TargetSpec>,
    itself: Itself<L>,
) -> Option<Vec<u16>> {
    let spell = itself.spell?;
    (itself.chosen == 0 && s.chosen(spell).is_none() && specs.any(chooses)).then(|| {
        types(t)
            .map(|n| u16::try_from(n).expect("one more than a byte"))
            .collect()
    })
}

/// Whether the caster of `entry`, on top of the stack, chooses a creature type before the targets
/// of `spec`, "up to [number]" of them among these. One with no target to choose, for an X of 0, is
/// not asked: nothing reads the answer.
#[inline]
pub(in crate::casting) fn asks<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    spec: &TargetSpec,
) -> bool {
    t.can(Capability::ReadsChosen) && chooses(spec) && yet_to_choose(s, entry, spec)
}

#[cold]
#[inline(never)]
fn yet_to_choose<L: Layout>(s: &State<L>, entry: &StackEntry<L>, spec: &TargetSpec) -> bool {
    spec.most(vellum_kernel::UnsignedNumber::to_u8_saturating(entry.x), 0) > 0
        && (entry.spell()).is_some_and(|spell| s.chosen(spell.slot).is_none())
}

/// The question of [`CastStep::TargetType`]: which of the creature types that enough creatures the
/// spell could target have. Where a rule prices the spell by its targets, some target of the type
/// must leave the cost payable.
#[cold]
#[inline(never)]
pub(in crate::casting) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<Decision<L>, Full> {
    let entry = top(s);
    let spell = entry.spell().expect("a spell chooses the type");
    let spec = target_spec(s, t, entry, c.spec).expect("the pending target spec");
    let required = spec.required_at(vellum_kernel::UnsignedNumber::to_u64(entry.x));
    let itself = Itself::top(entry);
    let left = spec.most(vellum_kernel::UnsignedNumber::to_u8_saturating(entry.x), 0);
    let aimed = Casting {
        step: CastStep::Target { left },
        ..*c
    };
    let affordable = |n: u16| {
        let value = ChosenValue::of_number(KIND, n).expect("a type offered");
        let mut probe = s.clone();
        // A table too small to try a type offers it as it is.
        probe.remember(spell.slot, Memo::Chosen(value)).is_err()
            || target_options(&probe, t, &aimed).count(&probe) > 0
    };
    // "Up to" requires none. The types offered are still those of some candidate, if any has
    // one, since the others would choose nothing. With no candidate at all, every type is.
    let some = || types(t).any(|n| of_type(s, t, spec, c.player, itself, n) > 0);
    let need = if required == 0 && some() { 1 } else { required };
    catalog::decision_among(
        t,
        c.player,
        KIND,
        Prompt::new(Purpose::CreatureType),
        Bitboard::single(spell.slot),
        |n| {
            of_type(s, t, spec, c.player, itself, u64::from(n) + 1) >= need
                // With none required, choosing no target pays whatever the type.
                && (required == 0 || !costs::priced(t) || affordable(n))
        },
    )
}

/// Remembers on the spell on top of the stack that its caster chose the type numbered `number`.
#[cold]
#[inline(never)]
pub(in crate::casting) fn choose<L: Layout>(s: &mut State<L>, number: u8) -> Result<(), Full> {
    let spell = top(s).spell().expect("a spell chooses the type");
    let value = ChosenValue::of_number(KIND, number.into()).expect("a type offered");
    s.remember(spell.slot, Memo::Chosen(value))
}
