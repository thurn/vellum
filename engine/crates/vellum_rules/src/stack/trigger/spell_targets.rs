//! The permanents a cast spell targets, which an ability that triggered on that cast names: "create
//! a token that's a copy of one of those permanents" ([`vellum_card::Objects::Carried`]).
//!
//! The ability asks which they are as it resolves ([CR 603.4]): "If the ability triggers, it checks
//! the stated condition again as it resolves." While the spell is on the stack its targets are read
//! there. Once it has left, they are those it had as it did, so a trigger keeps them beside the
//! spell from when it triggers ([`State::carry_targets`]), and an effect that changes the spell's
//! targets changes what is kept ([`changed`]).
//!
//! Implements: none. Reads the targets that CR 601.2c has the spell's controller choose.
//!
//! [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034

use vellum_card::{Ability, Trigger, Words};
use vellum_kernel::Number as _;

use super::ability;
use super::attack::names_carried;
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::layout::{Layout, Queue as _};
use crate::state::{
    AbilityRef, ObjectRef, PendingTrigger, StackItem, State, Target, TriggerInfo, TriggeredAbility,
};
use crate::table::GameTable;

/// The permanents `spell` targets now, or `None` if it has left the stack.
fn targeted<L: Layout>(s: &State<L>, spell: ObjectRef<L>) -> Option<Bitboard<L::Slot>> {
    let entry = s
        .stack()
        .iter()
        .find(|entry| entry.spell() == Some(spell))?;
    let mut permanents = Bitboard::EMPTY;
    for object in entry
        .targets
        .as_slice()
        .iter()
        .filter_map(|target| target.as_object())
    {
        if s.permanent(object).is_some() {
            permanents.insert(object.slot);
        }
    }
    Some(permanents)
}

/// The objects that `spell` targets, as it is on the stack or else as it last was there.
#[cold]
#[inline(never)]
pub(crate) fn of<L: Layout>(
    s: &State<L>,
    spell: ObjectRef<L>,
) -> impl Iterator<Item = ObjectRef<L>> + '_ {
    let entry = (s.stack().iter())
        .find(|entry| entry.spell() == Some(spell))
        .or_else(|| s.departed_spell(spell).map(|row| &row.entry));
    (entry.into_iter())
        .flat_map(|entry| entry.targets.as_slice())
        .filter_map(|target| target.as_object())
}

/// Has `pending`, an ability that triggered on a cast, carry the permanents the spell targets if
/// its effect names them.
#[cold]
#[inline(never)]
pub(super) fn carry<L: Layout>(
    s: &mut State<L>,
    ability: &Ability,
    pending: &mut PendingTrigger<L>,
) -> Result<(), Full> {
    if let Some(targets) = (pending.info.object)
        .filter(|_| names_carried(ability))
        .and_then(|spell| targeted(s, spell))
    {
        pending.info = s.carry_targets(pending.info, targets)?;
    }
    Ok(())
}

/// The permanents that the spell of `info`, of an ability that triggered on its cast, targets, or
/// targeted as it left the stack, that are still on the battlefield.
#[cold]
#[inline(never)]
pub(crate) fn named<L: Layout>(s: &State<L>, info: TriggerInfo<L>) -> Bitboard<L::Slot> {
    let kept = || {
        if info.carries_group() {
            s.carried_group(info)
        } else {
            Bitboard::EMPTY
        }
    };
    (info.object)
        .and_then(|spell| targeted(s, spell))
        .unwrap_or_else(kept)
}

/// Has each ability on the stack that triggered on the cast of the spell at `place` and carries its
/// targets ([`carry`]) carry the targets that spell has now, after an effect changed them.
#[cold]
#[inline(never)]
pub(crate) fn changed<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    place: usize,
) -> Result<(), Full> {
    let Some(spell) = s.stack()[place].spell() else {
        return Ok(());
    };
    let Some(targets) = targeted(s, spell) else {
        return Ok(());
    };
    for at in 0..s.stack().len() {
        let StackItem::Triggered { of, info, .. } = &s.stack()[at].item else {
            continue;
        };
        let info = *info;
        if info.object == Some(spell)
            && info.carries_group()
            && (super::ability(t, of).trigger())
                .is_some_and(vellum_card::Trigger::reads_targets_of_a_cast)
        {
            s.carry_new_targets(info, targets)?;
        }
    }
    Ok(())
}

/// How many different objects and players that the subject of `trigger` asks for the cast `spell`
/// targets, for an ability that says "that many" of them
/// ([`vellum_card::Trigger::counted_targets`]), or `None` for any other. The number is part of the
/// event, so a target that changes or leaves before the ability resolves is still one of them. An
/// object chosen for two instances of the word "target" is one creature, so it counts once, as it
/// does for a spell that "targets only" one object (see CR 115.9c).
#[cold]
#[inline(never)]
pub(super) fn counted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    trigger: &Trigger,
    of: &AbilityRef<L, TriggeredAbility>,
    spell: ObjectRef<L>,
) -> Option<L::Count> {
    let what = trigger.counted_targets()?;
    if !ability(t, of).counts_spell_targets() {
        return None;
    }
    let entry = (s.stack().iter()).find(|entry| entry.spell() == Some(spell))?;
    let source = of.source.map(|source| source.slot);
    let words = source.map_or(Words::NONE, |slot| s.words_of(slot));
    let x = source.map_or(0, crate::filter::source_as_x);
    let you = of.controller.seat();
    let targets = entry.targets.as_slice();
    let same = |a: &Target<L>, b: &Target<L>| {
        (a.as_object(), a.as_player(), a.as_ability())
            == (b.as_object(), b.as_player(), b.as_ability())
    };
    let count = (targets.iter().enumerate())
        .filter(|&(place, target)| {
            !targets[..place].iter().any(|before| same(before, target))
                && crate::filter::targets_match(s, t, &[*target], what, false, you, &words, x)
        })
        .count();
    Some(L::Count::saturating_from_usize(count))
}

/// The object the trigger keeps: `object`, what the event was about, or for an ability that
/// says "that artifact or creature" of the spell's target ([`Objects::TriggeringSpellTarget`]),
/// that target, read as the ability triggers (see CR 603.2). The trigger's shape is read first,
/// so that other triggers walk no effect.
///
/// [`Objects::TriggeringSpellTarget`]: vellum_card::Objects::TriggeringSpellTarget
pub(super) fn triggered_object<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    trigger: &Trigger,
    of: &AbilityRef<L, TriggeredAbility>,
    object: Option<ObjectRef<L>>,
) -> Option<ObjectRef<L>> {
    if !(trigger.names_one_target() && ability(t, of).names_triggering_spell_target()) {
        return object;
    }
    let entry = (s.stack().iter())
        .find(|entry| entry.spell().is_some_and(|spell| Some(spell) == object))?;
    entry.targets.as_slice().first()?.as_object()
}
