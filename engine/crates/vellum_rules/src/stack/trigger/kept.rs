//! Which permanents about to leave the battlefield keep their last-known information for an
//! ability that waits or resolves after they have left (see [CR 608.2h]): "the effect uses the
//! object's last known information." A game whose cards have no such ability keeps none.
//!
//! Implements: none. Keeps rows for the rules that read them.
//!
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h

use vellum_kernel::Number as _;
use vellum_kernel::filter::Evaluate as _;

use super::ability;
use crate::bitboard::Bitboard;
use crate::card::Ability;
use crate::fixed::Full;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::EventKind;
use crate::state::{LastKnown, ObjectRef, StackEntry, StackItem, State, Zone};
use crate::table::{Capabilities, Capability, GameTable};
use vellum_card::{Amount, Condition, Effect, Filter, Node, Objects, Players, SpecIx, Words};

/// What a card asks of an ability's source that has left which [`keep_marked_sources`] keeps. The
/// caller of [`keep`] tests these too, so that neither list can miss one that the other has.
pub(super) const MARKED_SOURCES: Capabilities = Capabilities::any_of([
    Capability::ReadsSaddled,
    Capability::ReadsSuspected,
    Capability::ReadsRenowned,
    Capability::RemembersCast,
    Capability::RemembersCastZone,
    Capability::ReadsCrewedBy,
    Capability::ReadsCrewerKinds,
    Capability::CombatDeclarations,
    Capability::ReadsDamagedPlayers,
    Capability::ReadsDamagedThisGame,
    Capability::RemembersAttacks,
    Capability::AttackedThisCombat,
    Capability::ReadsTappedSource,
    Capability::ReadsControlTurn,
    Capability::ReadsMonstrous,
]);

/// Keeps the rows of `phasing`, the permanents about to phase out, that an ability of this game
/// may read while they are phased out (see [CR 702.26b]): "a phased-out permanent is treated as
/// though it does not exist." The rows are dropped as the permanents phase in
/// ([`State::phase_in`]), after which their current characteristics are read again.
///
/// [CR 702.26b]: https://yawgatog.com/resources/magic-rules/#R70226b
pub(crate) fn keep_phasing<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    phasing: Bitboard<L::Slot>,
) -> Result<(), Full> {
    // See CR 702.26d: phasing out moves nothing to another zone.
    let phasing = s.in_game_order(t, phasing)?;
    let staying = phasing.iter().map(|&slot| (slot, Zone::Battlefield));
    keep(s, t, staying)
}

/// Keeps the row of each of `leaving`, a permanent with the zone it goes to, that an ability of
/// this game may read once it has left. One that is phasing out goes to no other zone, and its
/// zone is given as [`Zone::Battlefield`]: what is attached to it stays attached (see CR 702.26g),
/// so nothing needs to remember it as a former host.
pub(super) fn keep<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    leaving: impl Iterator<Item = (L::Slot, Zone)> + Clone,
) -> Result<(), Full> {
    if t.can(Capability::CopiesPermanentSource) {
        keep_copy_sources(s, t, leaving.clone())?;
    }
    if t.can(Capability::ReadsTriggeringController) {
        keep_triggering_objects(s, t, leaving.clone())?;
    }
    if t.can_either(Capability::ReadsPaid, Capability::ReadsGranter) {
        keep_paid_objects(s, t, leaving.clone())?;
    }
    if t.can_either(Capability::ReadsSourceStats, Capability::LorePutBy) {
        keep_source_stats(s, t, leaving.clone())?;
    }
    if t.can(Capability::ReadsDepartedHost) {
        keep_hosts(s, t, leaving.clone())?;
    }
    if t.can(Capability::WatchesActivations) {
        keep_activated_source(s, t, leaving.clone())?;
    }
    if t.can(Capability::ReadsChosen) {
        keep_choosers(s, t, leaving.clone())?;
    }
    if t.can(Capability::ExploresAfterLeaving) {
        keep_explorers(s, t, leaving.clone())?;
    }
    if t.can(Capability::ReadsDepartedConvokers) {
        for (slot, _) in leaving.clone() {
            if let Some(permanent) = s.permanent_at(slot) {
                s.keep_convoker(t, permanent)?;
            }
        }
    }
    if t.can(Capability::SharingTargets) {
        keep_sharing_targets(s, t, leaving.clone())?;
    }
    if t.can(Capability::LeavingCausesAgain)
        && t.listens_anywhere().hears(EventKind::PutIntoGraveyard)
    {
        keep_causes(s, t, leaving.clone())?;
    }
    if t.can(Capability::RemembersModes) {
        super::unchosen::keep_sources(s, t, leaving.clone())?;
    }
    if t.can_any(MARKED_SOURCES) || s.has_sheets() {
        keep_marked_sources(s, t, leaving.clone())?;
    }
    // These two come last, so that the rows the others made say it too.
    if t.can(Capability::ReadsBlockingAtDeath) {
        keep_blocking(s, t, leaving.clone())?;
    }
    if t.can(Capability::ReadsModified) {
        keep_modified(s, t, leaving)?;
    }
    Ok(())
}

/// Keeps the last-known information of a departing permanent whose ability is on top of the stack,
/// for a trigger on that ability being activated: whatever cost takes the permanent away, that of
/// the ability or that of a mana ability which pays for it, the activation is over only afterward
/// (see CR 602.2b). What is attached to the permanent remembers it, so that an Aura which watches
/// "enchanted artifact" still knows which that was ([`State::departed_host`]).
#[cold]
#[inline(never)]
fn keep_activated_source<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    leaving: impl Iterator<Item = (L::Slot, Zone)>,
) -> Result<(), Full> {
    let activated = (s.stack().last())
        .filter(|entry| matches!(entry.item, StackItem::Activated { .. }))
        .and_then(StackEntry::source);
    let Some(source) = activated else {
        return Ok(());
    };
    for (slot, to) in leaving {
        let Some(permanent) = s.permanent_at(slot) else {
            continue;
        };
        if source != permanent.into() {
            continue;
        }
        s.record_last_known(t, permanent)?;
        if t.can(Capability::ReadsDepartedHost) && to != Zone::Battlefield {
            for i in 0..s.battlefield().len() {
                let attached = s.battlefield()[i];
                if s.object(attached).attached_to() == Some(slot) {
                    s.remember_host(attached, source)?;
                }
            }
        }
    }
    Ok(())
}

/// Says in the row of each departing blocking creature that it was blocking, and makes that row
/// for one that is the source of an ability waiting or on the stack (see CR 608.2h): "the effect
/// uses the object's last known information." Its combat role is still there to read.
#[cold]
#[inline(never)]
fn keep_blocking<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    leaving: impl Iterator<Item = (L::Slot, Zone)>,
) -> Result<(), Full> {
    for (slot, _) in leaving {
        let Some(permanent) = s.permanent_at(slot) else {
            continue;
        };
        if !s.object(slot).is_blocking() {
            continue;
        }
        let source = Some(permanent.into());
        if s.stack().iter().any(|entry| entry.source() == source)
            || (s.triggers().iter()).any(|pending| pending.of.source == source)
        {
            s.record_last_known(t, permanent)?;
        }
        s.note_blocking(permanent.into());
    }
    Ok(())
}

/// Says in the row of each departing permanent whether it was modified, and makes that row for a
/// modified source of an ability waiting or on the stack. "Whenever Ian the Reckless attacks, if
/// it's modified" is asked again as the ability resolves (see CR 603.4), of the permanent as it
/// last existed if it has left (see [CR 608.2h]): "the effect uses the object's last known
/// information." Every permanent of the event is still on the battlefield, so its Auras and
/// Equipment are still attached to it.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
fn keep_modified<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    leaving: impl Iterator<Item = (L::Slot, Zone)>,
) -> Result<(), Full> {
    for (slot, _) in leaving {
        let Some(permanent) = s.permanent_at(slot) else {
            continue;
        };
        let you = s.controller(slot);
        let modified = Filter::Modified.matches(s, t, slot, you, &Words::NONE);
        let source = Some(permanent.into());
        if modified
            && (s.stack().iter().any(|entry| entry.source() == source)
                || (s.triggers().iter()).any(|pending| pending.of.source == source))
        {
            s.record_last_known(t, permanent)?;
        }
        s.note_modified(permanent.into(), modified);
    }
    Ok(())
}

/// Keeps the departing source of an ability that can make a token copy of it. The row is
/// taken after matching leaves triggers, while all permanents in the batch are still
/// present (see [CR 608.2h]): "the effect uses the object's last known information."
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
fn keep_copy_sources<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    leaving: impl Iterator<Item = (L::Slot, Zone)>,
) -> Result<(), Full> {
    for (slot, _) in leaving {
        let Some(permanent) = s.permanent_at(slot) else {
            continue;
        };
        let source = Some(permanent.into());
        let waiting = s
            .triggers()
            .iter()
            .map(|pending| &pending.of)
            .chain(s.delayed().iter().map(|delayed| &delayed.of))
            .any(|of| of.source == source && ability(t, of).copies_permanent_source());
        if waiting
            || s.stack().iter().any(|entry| {
                entry.source() == source
                    && entry
                        .ability_in(t)
                        .is_some_and(Ability::copies_permanent_source)
            })
        {
            s.record_last_known(t, permanent)?;
        }
    }
    Ok(())
}

/// Keeps the last-known information of each departing permanent that a waiting trigger or an
/// ability on the stack triggered on, when that ability names the permanent's controller or
/// reads its power, toughness or counters (see [CR 608.2h]): "if it's no longer in that zone ... the
/// effect uses the object's last known information." The monarch's "Whenever a creature deals
/// combat damage to the monarch, its controller becomes the monarch" (see [CR 726.2]) still
/// finds that controller after the creature dies before the ability resolves, and evolve still
/// compares the size of a creature that left (see CR 702.100a). It keeps the same for a
/// departing source whose ability asks its owner, since a token that has ceased to exist leaves
/// no owner in its slot, and its owner's library is still shuffled (see CR 701.24c).
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
/// [CR 726.2]: https://yawgatog.com/resources/magic-rules/#R7262
#[cold]
#[inline(never)]
fn keep_triggering_objects<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    leaving: impl Iterator<Item = (L::Slot, Zone)>,
) -> Result<(), Full> {
    for (slot, _) in leaving {
        let Some(permanent) = s.permanent_at(slot) else {
            continue;
        };
        let object = Some(permanent.into());
        let reads = |source, triggered_on: Option<ObjectRef<L>>, ability: &Ability| {
            triggered_on == object && reads_triggering_object(ability)
                || source == object && reads_source_owner(ability)
                || triggered_on.is_some_and(|spell| {
                    reads_target_controllers(ability)
                        && super::spell_targets::of(s, spell).any(|it| Some(it) == object)
                })
        };
        let waiting = s.triggers().iter().any(|pending| {
            reads(
                pending.of.source,
                pending.info.object,
                ability(t, &pending.of),
            )
        });
        if waiting
            || s.stack().iter().any(|entry| {
                entry.ability_in(t).is_some_and(|ability| {
                    let triggered_on = entry.info().and_then(|info| info.object);
                    reads(entry.source(), triggered_on, ability)
                })
            })
        {
            s.record_last_known(t, permanent)?;
        }
    }
    Ok(())
}

/// Keeps the last-known information of each departing permanent that an ability waiting, delayed
/// or on the stack has explore or connive, as its source or as what it triggered on (see
/// [CR 701.44c]): "its last known information is used to determine which object explored and who
/// controlled it." The same is so of conniving (see CR 701.50b).
///
/// [CR 701.44c]: https://yawgatog.com/resources/magic-rules/#R70144c
#[cold]
#[inline(never)]
fn keep_explorers<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    leaving: impl Iterator<Item = (L::Slot, Zone)>,
) -> Result<(), Full> {
    for (slot, _) in leaving {
        let Some(permanent) = s.permanent_at(slot) else {
            continue;
        };
        let object = Some(permanent.into());
        let explores = |source, triggered_on, ability: &Ability| {
            source == object && ability.explores_or_connives(Objects::This)
                || triggered_on == object && ability.explores_or_connives(Objects::TriggeredOn)
        };
        let waiting = s.triggers().iter().any(|pending| {
            explores(
                pending.of.source,
                pending.info.object,
                ability(t, &pending.of),
            )
        });
        if waiting
            || (s.delayed().iter())
                .any(|delayed| explores(delayed.of.source, None, ability(t, &delayed.of)))
            || s.stack().iter().any(|entry| {
                entry.ability_in(t).is_some_and(|ability| {
                    let triggered_on = entry.info().and_then(|info| info.object);
                    explores(entry.source(), triggered_on, ability)
                })
            })
        {
            s.record_last_known(t, permanent)?;
        }
    }
    Ok(())
}

/// Keeps the last-known information of each departing permanent an ability waiting or on the stack
/// names as what its cost took, or as what granted it (see [CR 608.2h]): "if it's no longer in that zone ... the effect
/// uses the object's last known information." Station's charge counters are still the tapped
/// creature's power after it dies in response.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
fn keep_paid_objects<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    leaving: impl Iterator<Item = (L::Slot, Zone)>,
) -> Result<(), Full> {
    for (slot, _) in leaving {
        let Some(permanent) = s.permanent_at(slot) else {
            continue;
        };
        let object = Some(permanent.into());
        // Enlist's "+X/+0" ability is a trigger, which carries the creature its cost tapped.
        let waiting = s.triggers().iter().any(|pending| {
            pending.info.object == object && reads_paid_object(ability(t, &pending.of))
        });
        if waiting
            || s.stack().iter().any(|entry| {
                entry.paid() == object
                    || entry.info().and_then(|info| info.object) == object
                        && entry.ability_in(t).is_some_and(reads_paid_object)
            })
        {
            s.record_last_known(t, permanent)?;
        }
    }
    Ok(())
}

/// Whether `ability` names what a cost took ([`Objects::Paid`]).
fn reads_paid_object(ability: &Ability) -> bool {
    let mut reads = false;
    ability.walk(&mut |node| {
        reads |= matches!(node, Node::Objects(Objects::Paid(_)));
    });
    reads
}

/// Keeps the last-known information of a departing source whose ability is waiting or on the
/// stack, in a game where an ability reads its source's power, toughness or counters, or what
/// its source was attached to.
/// An upkeep trigger can still be waiting when the legend rule puts its source into the
/// graveyard. See [CR 608.2h]: "if it's no longer in that zone ... the effect uses the object's
/// last known information."
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
fn keep_source_stats<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    leaving: impl Iterator<Item = (L::Slot, Zone)>,
) -> Result<(), Full> {
    for (slot, _) in leaving {
        let Some(permanent) = s.permanent_at(slot) else {
            continue;
        };
        let source = Some(permanent.into());
        if s.stack().iter().any(|entry| entry.source() == source)
            || s.triggers()
                .iter()
                .any(|pending| pending.of.source == source)
        {
            s.record_last_known(t, permanent)?;
            if t.can(Capability::CountsFormerAttachments) {
                s.keep_attachment_counts(t, permanent.into())?;
            }
            // "Tempest Efreet from anywhere": its ability gives its card another owner.
            if State::<L>::KEEPS_ANTE && t.for_ante() {
                s.follow_cards_of(permanent);
            }
        }
    }
    Ok(())
}

/// Keeps the last-known information of each departing permanent that chose a value as it entered,
/// such as a color or a player, and is the source of an ability waiting, delayed or on the stack,
/// which may read that value, or that is yet to choose a name for such an ability to read (see [CR 608.2h]): "if it's no longer in that zone ... the effect
/// uses the object's last known information."
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
fn keep_choosers<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    leaving: impl Iterator<Item = (L::Slot, Zone)>,
) -> Result<(), Full> {
    // Only an ability that goads by name reads one that is yet to be chosen.
    let names = t.rule_id(&vellum_card::GOADED).is_some();
    for (slot, _) in leaving {
        let Some(permanent) = s.permanent_at(slot) else {
            continue;
        };
        let source = Some(permanent.into());
        if s.chosen(slot).is_none() {
            if !names {
                continue;
            }
            // Two such abilities may each choose a name with nothing chosen before.
            let waiting = (s.triggers().iter()).any(|pending| {
                pending.of.source == source && ability(t, &pending.of).goads_named_here()
            });
            if waiting
                || s.stack().iter().any(|entry| {
                    entry.source() == source
                        && (entry.ability_in(t)).is_some_and(Ability::goads_named_here)
                })
            {
                s.record_last_known(t, permanent)?;
            }
            continue;
        }
        if s.stack().iter().any(|entry| entry.source() == source)
            || (s.triggers().iter()).any(|pending| pending.of.source == source)
            || (s.delayed().iter()).any(|delayed| delayed.of.source == source)
        {
            s.record_last_known(t, permanent)?;
        }
    }
    Ok(())
}

/// Keeps the last-known information of each departing permanent that the source of an ability
/// waiting or on the stack is attached to, or was as that source left, when the ability names
/// it (see [CR 608.2h]): "if it's no longer in that zone ... the effect uses the object's last
/// known information." An Aura's "enchanted creature deals damage equal to its power" still
/// finds the creature destroyed in response. A source that is still on the battlefield
/// remembers which permanent it was ([`State::remember_host`]), since the move detaches it.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
fn keep_hosts<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    leaving: impl Iterator<Item = (L::Slot, Zone)>,
) -> Result<(), Full> {
    for (slot, to) in leaving {
        let Some(permanent) = s.permanent_at(slot) else {
            continue;
        };
        let host: ObjectRef<L> = permanent.into();
        let on_host = |source: &ObjectRef<L>| {
            if s.is_current(*source) {
                s.object(source.slot).attached_to() == Some(slot)
            } else {
                (s.last_known(*source)).is_some_and(|row| row.attached_to() == Some(host))
            }
        };
        let mut named = false;
        let mut attached = Bitboard::<L::Slot>::EMPTY;
        let waiting = (s.triggers().iter())
            .filter_map(|pending| Some((pending.of.source?, Some(ability(t, &pending.of)))));
        let stacked =
            (s.stack().iter()).filter_map(|entry| Some((entry.source()?, entry.ability_in(t))));
        for (source, ability) in waiting.chain(stacked) {
            if on_host(&source) && ability.is_some_and(Ability::names_attached) {
                named = true;
                if s.is_current(source) && to != Zone::Battlefield {
                    attached.insert(source.slot);
                }
            }
        }
        if named {
            s.record_last_known(t, permanent)?;
            for i in 0..s.battlefield().len() {
                let source = s.battlefield()[i];
                if attached.contains(source) {
                    s.remember_host(source, host)?;
                }
            }
        }
    }
    Ok(())
}

/// [`keep_triggering_objects`] for the ability that is resolving, which is off the stack, before its
/// own instruction moves `leaving`: "Destroy that creature. You gain life equal to that creature's
/// toughness" reads the toughness that the creature last had (see CR 608.2h).
#[cold]
#[inline(never)]
pub(crate) fn keep_resolving_object<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    leaving: Bitboard<L::Slot>,
) -> Result<(), Full> {
    if let Some(object) = entry.info().and_then(|info| info.object)
        && leaving.contains(object.slot)
        && let Some(permanent) = s.permanent(object)
        && entry.ability_in(t).is_some_and(reads_triggering_object)
    {
        s.record_last_known(t, permanent)?;
    }
    Ok(())
}

/// [`keep_hosts`] for the ability that is resolving, which is off the stack, before its own
/// instruction moves `leaving` (see [CR 608.2h]): "or if the effect has moved it from a public
/// zone to a hidden zone, the effect uses the object's last known information." Once an
/// instruction has had the enchanted creature sacrificed, "its controller" is still the player
/// who controlled it.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
pub(crate) fn keep_resolving_host<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    leaving: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let Some(source) = entry.source() else {
        return Ok(());
    };
    let attached = s.is_current(source);
    let host = if attached {
        (s.object(source.slot).attached_to()).and_then(|slot| s.permanent_at(slot))
    } else {
        (s.last_known(source).and_then(LastKnown::attached_to)).and_then(|host| s.permanent(host))
    };
    let Some(host) = host.filter(|&host| leaving.contains(ObjectRef::from(host).slot)) else {
        return Ok(());
    };
    if !entry.ability_in(t).is_some_and(Ability::names_attached) {
        return Ok(());
    }
    s.record_last_known(t, host)?;
    if attached {
        s.remember_host(source.slot, host.into())?;
    }
    Ok(())
}

/// Keeps what each creature about to die was, and each permanent about to go to a graveyard that an
/// effect asks about, for an ability that triggers once it is there and an effect that asks
/// whether it dying caused that ([`vellum_card::Governed::asks_of_leaving`]). The Masamune's
/// ruling: "Look at each creature as it exists on the battlefield, taking into account continuous
/// effects".
#[cold]
#[inline(never)]
fn keep_causes<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    leaving: impl Iterator<Item = (L::Slot, Zone)>,
) -> Result<(), Full> {
    for (slot, to) in leaving {
        if to == Zone::Graveyard
            && let Some(permanent) = s.permanent_at(slot)
            && (super::times::Caused::dying(slot).is_asked_about(s, t)
                || super::times::death_is_silent(s, t, slot, to))
        {
            s.record_last_known(t, permanent)?;
        }
    }
    Ok(())
}

/// Whether a later spec of `entry`'s ability says "that player controls", "that shares a card
/// type with it" or "with equal or lesser mana value" of the target of the spec `ix`, whose
/// controller, card types or mana value are then read after it has left.
fn followed<L: Layout>(t: &GameTable, entry: &StackEntry<L>, ix: SpecIx) -> bool {
    let specs = entry.ability_in(t).map(Ability::targets);
    specs.is_some_and(|specs| {
        specs
            .iter()
            .any(|spec| spec.follows().map(usize::from) == Some(ix.index()))
    })
}

/// Keeps the last-known information of each departing target of an ability on the stack whose
/// targets must share a creature type ([`vellum_card::TargetSpec::sharing`]) or none
/// ([`vellum_card::TargetSpec::sharing_no_creature_type`]), or have different
/// controllers ([`vellum_card::TargetSpec::different`]): the other target is legal while it has
/// a type this one had as it left, or another controller (see CR 608.2b).
#[cold]
#[inline(never)]
fn keep_sharing_targets<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    leaving: impl Iterator<Item = (L::Slot, Zone)>,
) -> Result<(), Full> {
    for (slot, _) in leaving {
        let Some(permanent) = s.permanent_at(slot) else {
            continue;
        };
        let object = Some(permanent.into());
        if s.stack().iter().any(|entry| {
            entry.targets.iter().any(|target| {
                target.as_object() == object
                    && (crate::casting::target_spec(s, t, entry, target.spec()).is_some_and(
                        |spec| {
                            spec.sharing.is_some()
                                || spec.no_shared_type
                                || spec.different == Some(vellum_card::Quality::Controller)
                        },
                    ) || followed(t, entry, target.spec()))
            })
        }) {
            s.record_last_known(t, permanent)?;
        }
    }
    Ok(())
}

/// [`keep_sharing_targets`] for cards leaving a graveyard: of two target creature cards that
/// share a creature type, the one that stays is legal while it has a type the other had as it
/// left (see CR 608.2b).
#[cold]
#[inline(never)]
pub(super) fn keep_sharing_cards<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    leaving: impl Iterator<Item = L::Slot>,
) -> Result<(), Full> {
    for slot in leaving {
        let object = Some(s.object_ref(slot));
        if s.stack().iter().any(|entry| {
            entry.targets.iter().any(|target| {
                target.as_object() == object
                    && crate::casting::target_spec(s, t, entry, target.spec())
                        .is_some_and(|spec| spec.sharing.is_some())
            })
        }) {
            let keywords = s.keywords(t, slot);
            s.record_source(t, slot, keywords)?;
        }
    }
    Ok(())
}

/// A waiting ability can still ask about its source after it leaves. See CR 608.2h,
/// "the effect uses the object's last known information." Keep the departing permanent
/// if it has a fact the ability could read, such as who crewed it, which players it
/// damaged this game or the stickers on it. With none of those facts, a missing row gives the same answers.
#[cold]
#[inline(never)]
fn keep_marked_sources<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    leaving: impl Iterator<Item = (L::Slot, Zone)>,
) -> Result<(), Full> {
    let tapped = t.can(Capability::ReadsTappedSource);
    for (slot, _) in leaving {
        let Some(permanent) = s.permanent_at(slot) else {
            continue;
        };
        let declared = t.can(Capability::CombatDeclarations) && s.declared_this_combat(slot);
        let monstrous = t.can(Capability::ReadsMonstrous) && s.is_monstrous(slot);
        if !s.was_cast_by_anyone(slot)
            && s.cast_from(slot).is_none()
            && s.crewers(slot) == 0
            && s.crewer_kinds(slot) == L::Count::ZERO
            && s.combat_damaged(slot).is_empty()
            && (!t.can(Capability::ReadsDamagedThisGame)
                || s.players_damaged_this_game(slot).is_empty())
            && !declared
            && !monstrous
            && !s.attacked_this_turn(slot)
            && !s.came_under_control_this_turn(slot)
            && !(tapped && s.object(slot).is_tapped())
            && !s.is_stickered(slot, None)
            && !s.marks(slot).intersects(
                vellum_kernel::memos::ObjectMarks::SADDLED
                    .union(vellum_kernel::memos::ObjectMarks::SUSPECTED)
                    .union(vellum_kernel::memos::ObjectMarks::RENOWNED)
                    .union(vellum_kernel::memos::ObjectMarks::ATTACKED_THIS_COMBAT),
            )
        {
            continue;
        }
        let source = Some(permanent.into());
        if s.stack().iter().any(|entry| entry.source() == source)
            || s.triggers()
                .iter()
                .any(|pending| pending.of.source == source)
        {
            s.record_last_known(t, permanent)?;
            if declared {
                s.keep_declaration(permanent.into());
            }
        }
    }
    Ok(())
}

/// Whether `ability` names the controller or owner of the object it triggered on, as telling it to
/// endure does, copies it, or reads its power, base power, toughness, mana value, counters, colors
/// or card types.
fn reads_triggering_object(ability: &Ability) -> bool {
    let mut reads = ability.endures(Objects::TriggeredOn) || ability.copies_triggered_on();
    ability.walk(&mut |node| {
        if let Node::Condition(Condition::Is(Objects::TriggeredOn, filter)) = node {
            reads |= vellum_kernel::last_known::reads_characteristics(filter)
                || vellum_kernel::last_known::reads_counter_filter(filter);
        }
        reads |= matches!(
            node,
            Node::Filter(
                Filter::SharesOneOf(_, Objects::TriggeredOn)
                    | Filter::SharesColorWithObjects(Objects::TriggeredOn)
                    | Filter::SharesCreatureTypeWithObjects(Objects::TriggeredOn)
            )
        );
        reads |= matches!(
            node,
            Node::Condition(
                Condition::Cast(Objects::TriggeredOn)
                    | Condition::WasCast(Objects::TriggeredOn)
                    | Condition::StrictlyGreatestPower(Objects::TriggeredOn)
                    | Condition::Is(Objects::TriggeredOn, Filter::SharesCardTypeWith(_))
            ) | Node::Players(
                Players::ControllerOf(Objects::TriggeredOn)
                    | Players::OwnerOf(Objects::TriggeredOn | Objects::TriggeredOnIn(_))
            ) | Node::Amount(
                Amount::Power(Objects::TriggeredOn | Objects::Carried)
                    | Amount::BasePower(Objects::TriggeredOn)
                    | Amount::Toughness(Objects::TriggeredOn)
                    | Amount::ManaValue(Objects::TriggeredOn | Objects::Carried)
                    | Amount::ManaSymbols {
                        objects: Objects::TriggeredOn,
                        ..
                    }
                    | Amount::AllCounters(Objects::TriggeredOn)
                    | Amount::Counters(Objects::TriggeredOn, _)
            )
        );
    });
    reads
}

/// Whether `ability`, of a cast trigger, names the controllers of what the spell targets, or the
/// opponents other than them.
fn reads_target_controllers(ability: &Ability) -> bool {
    let others = |effect: &Effect| {
        matches!(
            effect,
            Effect::OnStack(vellum_card::StackEffect::CopyForOtherOpponents)
        )
    };
    if (ability.data_effects()).any(|effect| effect.any(&others)) {
        return true;
    }
    if !(ability.trigger()).is_some_and(vellum_card::Trigger::reads_targets_of_a_cast) {
        return false;
    }
    let mut reads = false;
    ability.walk(&mut |node| {
        reads |= matches!(node, Node::Players(Players::ControllerOf(Objects::Carried)));
    });
    reads
}

/// Whether `ability` names the owner of its own source, as "shuffle it into its owner's library"
/// does of the card that has it.
fn reads_source_owner(ability: &Ability) -> bool {
    let mut reads = false;
    ability.walk(&mut |node| {
        reads |= matches!(node, Node::Players(Players::OwnerOf(Objects::This)));
    });
    reads
}
