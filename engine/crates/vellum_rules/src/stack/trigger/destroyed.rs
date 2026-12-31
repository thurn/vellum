//! Triggered abilities that watch a permanent be destroyed, by anything or by a spell or ability
//! an opponent controls, or be put into a graveyard by such a spell or ability (see [CR 701.8a](https://yawgatog.com/resources/magic-rules/#R7018a)).
//!
//! Implements: none. Matches destruction triggers under the rules declared by its parent module.

use vellum_kernel::Number as _;

use super::subject::MatchSubject;
use super::{
    Departure, enqueue, keep_last_known, look_back, of_permanent, other_zones, visit_kind,
};
use crate::bitboard::Bitboard;
use crate::card::{Trigger, TriggerEvent, Words};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::{EventKind, Reason};
use crate::state::{AbilityRef, PendingTrigger, State, TriggerInfo, TriggeredAbility, Zone};
use crate::table::GameTable;
use vellum_kernel::stacks::TriggerBatch as _;

/// Matches each ability that triggers when a permanent is destroyed by a spell or ability that
/// `by` controls, against `destroyed` (the permanents still being destroyed after replacement
/// effects, before any leaves the battlefield).
#[cold]
#[inline(never)]
pub(crate) fn match_destroyed_by_opponent<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    destroyed: Bitboard<L::Slot>,
    by: Seat,
) -> Result<(), Full> {
    if destroyed.is_empty() || !t.listens_anywhere().hears(EventKind::DestroyedByOpponent) {
        return Ok(());
    }
    let kind = EventKind::DestroyedByOpponent;
    let mut to_enqueue = Vec::new();
    for i in 0..s.battlefield().len() {
        let slot = s.battlefield()[i];
        let what = s.definition(slot);
        if !what.may_listen(t).hears(kind) {
            continue;
        }
        let (card, face) = what.record(t);
        let words = s.words_of(slot);
        let of = of_permanent(s, slot, card, face, TriggeredAbility::default());
        for l in t.listeners(card, face, kind) {
            if waits_for_destruction(l.trigger) && s.has_ability(slot, l.ability) {
                let ability = TriggeredAbility::own(l.ability);
                collect_matches(
                    s,
                    t,
                    destroyed,
                    by,
                    l.trigger,
                    AbilityRef { ability, ..of },
                    words,
                    &mut to_enqueue,
                );
            }
        }
    }
    for pending in to_enqueue {
        enqueue(s, t, pending)?;
    }
    if t.listens_granted().hears(kind) && !s.grant_rows().is_empty() {
        other_zones::match_granted(s, t, kind, None, &mut |s, trigger, of, words| {
            if !waits_for_destruction(trigger) {
                return Ok(());
            }
            let mut granted = Vec::new();
            let resolved = words.unwrap_or_else(|| {
                of.source
                    .map_or(Words::NONE, |source| s.words_of(source.slot))
            });
            collect_matches(s, t, destroyed, by, trigger, of, resolved, &mut granted);
            for mut pending in granted {
                if let Some(words) = words {
                    pending.words = Some(s.capture_ability_words(words)?);
                }
                enqueue(s, t, pending)?;
            }
            Ok(())
        })?;
    }
    Ok(())
}

/// Matches each ability that triggers when a permanent is destroyed ([`TriggerEvent::Destroyed`])
/// against each of `destroyed`, the permanents still destroyed after the replacement effects: by an
/// instruction, or by the state-based actions for lethal damage and deathtouch (see CR 701.8b). None
/// has left the battlefield, so an ability sees each as it last existed there, and one whose source
/// is destroyed with them triggers too (see CR 603.10a).
#[cold]
#[inline(never)]
pub(crate) fn match_destroyed<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    destroyed: Bitboard<L::Slot>,
) -> Result<(), Full> {
    for slot in destroyed.one_per_stack().sorted(|slot| slot) {
        let object = s.object_ref(slot);
        let waiting = s.triggers().len();
        visit_kind(
            s,
            t,
            EventKind::DestroyedByOpponent,
            &mut |s, trigger, of, words| {
                if trigger.event != TriggerEvent::Destroyed {
                    return Ok(());
                }
                let own = words.unwrap_or_else(|| {
                    (of.source).map_or(Words::NONE, |source| s.words_of(source.slot))
                });
                let to = Zone::Graveyard;
                let left = Departure {
                    object,
                    to,
                    reason: Reason::Destroy,
                };
                look_back(s, t, trigger, of, &own, left, words.is_some())
            },
        )?;
        keep_last_known(s, t, object, waiting)?;
    }
    Ok(())
}

/// Whether `trigger`, indexed with those on what an opponent causes, waits for a destruction and not
/// for whatever puts a permanent into a graveyard ([`match_put_by_opponent`]).
fn waits_for_destruction(trigger: &Trigger) -> bool {
    trigger.event == TriggerEvent::DestroyedByOpponentSpellOrAbility && !trigger.batched
}

/// Matches each ability that triggers as a spell or ability an opponent controls puts a permanent
/// into a graveyard ([`TriggerEvent::PutIntoGraveyardByOpponent`]) against the permanent in `slot`,
/// before it moves (see CR 603.10a). `by` controls the spell or ability that is resolving. A
/// permanent that a replacement effect sends elsewhere is not among those the caller names.
#[cold]
#[inline(never)]
pub(crate) fn match_put_by_opponent<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    slot: L::Slot,
    by: Seat,
) -> Result<(), Full> {
    let object = s.object_ref(slot);
    let waiting = s.triggers().len();
    visit_kind(
        s,
        t,
        EventKind::DestroyedByOpponent,
        &mut |s, trigger, of, words| {
            if trigger.event != TriggerEvent::PutIntoGraveyardByOpponent
                || !s.opponents_of(of.controller.seat()).contains(by)
            {
                return Ok(());
            }
            let own = words.unwrap_or_else(|| {
                (of.source).map_or(Words::NONE, |source| s.words_of(source.slot))
            });
            let to = Zone::Graveyard;
            let left = Departure {
                object,
                to,
                reason: Reason::Destroy,
            };
            look_back(s, t, trigger, of, &own, left, words.is_some())
        },
    )?;
    keep_last_known(s, t, object, waiting)
}

#[expect(clippy::too_many_arguments, reason = "trigger matching context")]
fn collect_matches<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    destroyed: Bitboard<L::Slot>,
    by: Seat,
    trigger: &Trigger,
    of: AbilityRef<L, TriggeredAbility>,
    words: Words,
    out: &mut Vec<PendingTrigger<L>>,
) {
    let controller = of.controller.seat();
    if !s.opponents_of(controller).contains(by) {
        return;
    }
    let subject = MatchSubject {
        state: s,
        table: t,
        subject: &trigger.subject,
        source: of.source.map(|source| source.slot),
        controller,
    };
    for destroyed_slot in destroyed.one_per_stack().sorted(|slot| slot) {
        let object = s.object_ref(destroyed_slot);
        if subject.matches(object, || words) {
            out.push(PendingTrigger {
                of,
                info: TriggerInfo::new(Some(object), by, L::Count::ZERO),
                words: None,
                // Each token of a stack that was destroyed triggers the ability.
                batch: L::Batch::of(s.multiplicity(destroyed_slot), false).unwrap_or_default(),
            });
        }
    }
}
