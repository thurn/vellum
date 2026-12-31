//! How often a triggered ability may trigger in a turn: once or twice, only until its action is
//! taken, or for the first time.
//!
//! Implements: none. Limits triggers under the rules declared by its parent module.

use vellum_card::OneAtATime;
use vellum_kernel::Number as _;
use vellum_kernel::stacks::TriggerBatch as _;

use super::{MatchedEvent, times};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{
    AbilityMask as _, AbilityRef, GrantRef, GrantRow, GrantSource, ObjectRef, StackItem, State,
    TriggeredAbility,
};
use crate::table::{Capability, GameTable};

/// How many of the `wanted` triggers of an ability that triggers only `most` times each turn
/// ([`crate::card::Limit::most_triggers`]) may trigger now, recording them on its source, which
/// forgets them as the turn ends and as it becomes a new object (see CR 400.7). An additional
/// time another effect gives the ability is one of the wanted ones. An ability that several
/// effects grant the source is as many abilities, each with a limit of its own, recorded with
/// the object that grants it ([`State::note_grant_triggered`]). An ability with no source
/// object has nothing to keep it on and always triggers. Asked only in a game whose table has
/// [`crate::table::Capability::AbilityUsedThisTurn`], which such an ability sets.
///
/// No rule defines the sentence; speed's ability uses it (see [CR 702.179d]): "This ability
/// triggers only once each turn."
///
/// [CR 702.179d]: https://yawgatog.com/resources/magic-rules/#R702179d
#[cold]
#[inline(never)]
pub(super) fn claim<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
    most: u8,
    wanted: u64,
) -> Result<u64, Full> {
    let Some(source) = of.source.filter(|&source| s.is_current(source)) else {
        return Ok(wanted);
    };
    let (slot, number) = (source.slot, of.ability.number());
    let Some(vellum_card::FaceAbility::Grant(grant)) = of.ability.face_ability() else {
        return claim_own(s, of, slot, most.into(), wanted);
    };
    let ability = GrantRef::<L>::on_face(t, of.card, of.face, grant);
    let mut claimed = 0;
    while claimed < wanted
        && let Some(granter) = least_triggered(s, of, slot, ability, most)
    {
        s.note_grant_triggered(slot, granter, of.card, number)?;
        claimed += 1;
    }
    // What is left is for the grants of no object, and for an ability no longer granted, which
    // has the limit of one.
    let (mut any, mut others) = (false, 0);
    for from in granters(s, slot, ability) {
        any = true;
        others += u64::from(!matches!(from, GrantSource::Permanent(_)));
    }
    let others = if any { others } else { 1 };
    Ok(claimed + claim_own(s, of, slot, u64::from(most) * others, wanted - claimed)?)
}

/// [`claim`] for an ability of the permanent in `slot` that no object grants it, which may
/// trigger `most` times in all.
fn claim_own<L: Layout>(
    s: &mut State<L>,
    of: &AbilityRef<L, TriggeredAbility>,
    slot: L::Slot,
    most: u64,
    wanted: u64,
) -> Result<u64, Full> {
    let number = of.ability.number();
    let left = most.saturating_sub(s.triggered_this_turn(slot, of.card, number));
    let claimed = wanted.min(left);
    for _ in 0..claimed {
        s.note_triggered(slot, of.card, number)?;
    }
    Ok(claimed)
}

/// Whether the ability `of`, which `row` grants its source, has triggered as many times this turn
/// as it may. [`claim`] is not told which grant triggers, so a grant that is used up is passed over
/// before it is matched. Otherwise its trigger would be counted against another grant's limit.
#[inline]
pub(super) fn used_up<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
    row: GrantRow<L>,
) -> bool {
    t.can(Capability::AbilityUsedThisTurn) && has_used_up(s, t, of, row)
}

/// [`used_up`], in a game with an ability that has such a limit.
#[cold]
#[inline(never)]
fn has_used_up<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
    row: GrantRow<L>,
) -> bool {
    let (Some(most), Some(source)) = (super::ability(t, of).limit().most_triggers(), of.source)
    else {
        return false;
    };
    let GrantSource::Permanent(granter) = row.source else {
        return false;
    };
    let granter = s.object_ref(granter);
    s.grant_triggered_this_turn(source.slot, granter, of.card, of.ability.number())
        >= u64::from(most)
}

/// Where each effect comes from that grants the permanent in `slot` the ability `ability`.
fn granters<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    ability: GrantRef<L>,
) -> impl Iterator<Item = GrantSource<L>> + '_ {
    let held = s.granted_to(slot);
    OneAtATime(
        (s.grant_rows().iter().enumerate())
            .filter(move |&(k, row)| held.has_row(k) && row.as_grant_ref() == Some(ability))
            .map(|(_, row)| row.source),
    )
}

/// Of the objects that grant the permanent in `slot` the ability `of`, the one whose grant has
/// triggered the fewest times this turn, if that is fewer than `most`. Each grants an ability
/// with a limit of its own, and one that left and came back is a new object that grants a new
/// ability (see CR 400.7).
fn least_triggered<L: Layout>(
    s: &State<L>,
    of: &AbilityRef<L, TriggeredAbility>,
    slot: L::Slot,
    ability: GrantRef<L>,
    most: u8,
) -> Option<ObjectRef<L>> {
    let number = of.ability.number();
    granters(s, slot, ability)
        .filter_map(|from| match from {
            GrantSource::Permanent(granter) => Some(s.object_ref(granter)),
            GrantSource::Effect(_) | GrantSource::Counter | GrantSource::Sticker(_) => None,
        })
        .map(|granter| {
            let times = s.grant_triggered_this_turn(slot, granter, of.card, number);
            (times, granter)
        })
        .filter(|&(times, _)| times < u64::from(most))
        .min_by_key(|&(times, _)| times)
        .map(|(_, granter)| granter)
}

/// [`claim`] for a batch of triggers that would be queued `rounds` times: how many times to
/// queue it, once cut to one trigger for each member of its source's stack.
pub(super) fn claim_batch<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
    most: u8,
    (batch, rounds): (&mut L::Batch, u64),
) -> Result<u64, Full> {
    let members = (of.source)
        .filter(|&source| s.is_current(source))
        .map_or(1, |source| s.multiplicity(source.slot));
    let each = batch.count().div_ceil(members);
    let claimed = claim(s, t, of, most, each.saturating_mul(rounds))?;
    *batch = times::once_each_turn(s, of.source, *batch);
    Ok(claimed)
}

/// Claims the single trigger of an ability that says "This ability triggers only once"
/// ([`crate::card::Ability::triggers_only_once`]): returns 1 if this permanent's ability has
/// not yet triggered and records it on the source object (which survives turns and controller
/// changes, and resets when the permanent becomes a new object, see CR 400.7), or 0 once it
/// has triggered. Even if an effect would make the ability trigger an additional time (see
/// CR 603.2d), it triggers at most once. An ability with no source object always triggers. The
/// record does not say which object grants the ability, because no card grants one with this limit.
#[cold]
#[inline(never)]
pub(super) fn claim_once<L: Layout>(
    s: &mut State<L>,
    of: &AbilityRef<L, TriggeredAbility>,
    wanted: u64,
) -> Result<u64, Full> {
    if wanted == 0 {
        return Ok(0);
    }
    let Some(source) = of.source.filter(|&source| s.is_current(source)) else {
        return Ok(wanted);
    };
    let ability = vellum_kernel::memos::AbilityKey::numbered(of.ability.number());
    if s.ability_used_once(source.slot, ability) {
        return Ok(0);
    }
    s.mark_ability_used_once(source.slot, ability)?;
    Ok(1)
}

/// [`claim_once`] for a batch of triggers that would be queued `rounds` times.
pub(super) fn claim_once_batch<L: Layout>(
    s: &mut State<L>,
    of: &AbilityRef<L, TriggeredAbility>,
    (batch, rounds): (&mut L::Batch, u64),
) -> Result<u64, Full> {
    let members = (of.source)
        .filter(|&source| s.is_current(source))
        .map_or(1, |source| s.multiplicity(source.slot));
    let each = batch.count().div_ceil(members);
    let claimed = claim_once(s, of, each.saturating_mul(rounds))?;
    *batch = times::once_each_turn(s, of.source, *batch);
    Ok(claimed)
}

/// Whether the ability triggers for the first time this turn, recording that it has in the
/// record an activated ability's "Activate only once each turn" keeps, which the turn clears.
fn first_this_turn<L: Layout>(
    s: &mut State<L>,
    of: &AbilityRef<L, TriggeredAbility>,
) -> Result<bool, Full> {
    let Some(source) = of.source.filter(|&source| s.is_current(source)) else {
        return Ok(true);
    };
    let ability = vellum_kernel::memos::AbilityKey::numbered(of.ability.number());
    if s.ability_used_this_turn(source.slot, ability) {
        return Ok(false);
    }
    s.mark_ability_used(source.slot, ability)?;
    Ok(true)
}

/// Whether a triggered ability that says "Do this only once each turn"
/// ([`crate::card::Ability::do_only_once_each_turn`]) may trigger now: its source's
/// controller has not taken its action this turn ([CR 603.2h]): "A triggered ability may
/// have an instruction followed by “Do this only once each turn.” This ability triggers only
/// if its source’s controller has not yet taken the indicated action that turn." The action
/// is recorded on the source as the ability resolves ([`took_action_once`]), in the record
/// an activated ability's "Activate only once each turn" keeps, which the turn clears. Unlike
/// that record it is of the one player who took the action, so a player who gains control of the
/// permanent later in the turn may still take it. Nothing is recorded here, so a trigger whose
/// action is declined leaves the ability free to trigger again. A source that has left the
/// battlefield has no such record, so for its triggers that
/// still wait to resolve this reads the note kept apart from it
/// ([`State::note_action_taken`]). An ability with no source object always triggers.
///
/// [CR 603.2h]: https://yawgatog.com/resources/magic-rules/#R6032h
#[cold]
#[inline(never)]
pub(crate) fn action_not_taken<L: Layout>(
    s: &State<L>,
    of: &AbilityRef<L, TriggeredAbility>,
) -> bool {
    let Some(source) = of.source else {
        return true;
    };
    let number = of.ability.number();
    let player = of.controller.seat();
    if s.is_current(source) {
        let ability = vellum_kernel::memos::AbilityKey::numbered(number).used_by(player);
        !s.ability_used_this_turn(source.slot, ability)
    } else {
        !s.action_taken(player, source, of.card, number)
    }
}

/// Records that the controller of a resolving "Do this only once each turn" ability took its
/// action, answering yes or paying, so the ability doesn't trigger again for them this turn (see
/// [`action_not_taken`]). Kept on the ability's source while it is the same object. When another
/// trigger of the same ability is waiting, or the source has left already, it is also noted apart
/// from the source, so that those triggers do nothing after the source leaves. A source that
/// returns is a new object, whose ability may trigger (see CR 400.7).
#[cold]
#[inline(never)]
pub(crate) fn took_action_once<L: Layout>(
    s: &mut State<L>,
    of: &AbilityRef<L, TriggeredAbility>,
) -> Result<(), Full> {
    let Some(source) = of.source else {
        return Ok(());
    };
    let number = of.ability.number();
    let player = of.controller.seat();
    let same = |other: &AbilityRef<L, TriggeredAbility>| {
        other.source == of.source && other.card == of.card && other.ability == of.ability
    };
    let current = s.is_current(source);
    let waiting = s.triggers().iter().any(|pending| same(&pending.of))
        || s.stack()
            .iter()
            .any(|entry| matches!(&entry.item, StackItem::Triggered { of, .. } if same(of)));
    if waiting || !current {
        s.note_action_taken(player, source, of.card, number)?;
    }
    let ability = vellum_kernel::memos::AbilityKey::numbered(number).used_by(player);
    if current && !s.ability_used_this_turn(source.slot, ability) {
        s.mark_ability_used(source.slot, ability)?;
    }
    Ok(())
}

/// Whether a triggered ability that says "for the first time each turn"
/// ([`crate::card::Ability::first_time_each_turn`]) triggers on `e`, an event that matched its
/// whole trigger. For a player's life gain or loss, it is that player's first this turn: the
/// gain says so, and a loss is the first when all the life the player lost this turn is the
/// life this loss took, which the count already holds. Combat damage is one loss for each
/// player in each damage step. Attended Healer's ruling: "An ability that triggers whenever
/// you gain life 'for the first time each turn' won't trigger if you gain life during a turn
/// before the permanent with that ability is on the battlefield, even if you gain life again
/// later in the turn."
///
/// For becoming the target of a spell or ability, it is a first time where no player the trigger
/// names controlled a spell or ability that targeted the object earlier this turn, which the
/// object remembers of each player ([`crate::casting::targeted`]). Seedglaive Mentor's ruling:
/// "that ability will trigger if that creature hasn't yet been the target of a spell or ability
/// you control this turn." So a player who has just gained control of the creature is asked about
/// their own spells and abilities alone, the one that gave them control among them.
///
/// For an attack with enough total power, it is a first time where the attacking player, the
/// ability's controller, declared that much in no earlier combat of the turn
/// ([`State::attacked_with_total_power_earlier`]). Desert Were-Worm's ruling: it "will only
/// trigger if creatures you attacked with had power 12 or greater at the time you attacked."
///
/// For any other event that happens to the ability's own object, its first is the first since the
/// turn began that the object had the ability, which the object records as an activated
/// ability's "Activate only once each turn" does, and the turn clears. The record is written
/// before any intervening "if" is checked, so a first time whose condition is false still uses
/// it up. No rule defines the phrase.
#[cold]
#[inline(never)]
pub(super) fn first_time<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
    e: &MatchedEvent<L>,
) -> Result<bool, Full> {
    if let MatchedEvent::LifeGained { first, .. } = *e {
        return Ok(first);
    }
    if let MatchedEvent::LifeLost { player, amount } = *e {
        return Ok(s
            .counted(
                t,
                crate::state::Count::LifeLost,
                vellum_card::Span::ThisTurn,
                player,
            )
            .to_i64()
            == amount.to_i64());
    }
    if let MatchedEvent::DiscardBatch { player, cards, .. } = *e {
        let trigger = super::ability(t, of).trigger();
        if let Some(filter) = trigger.and_then(vellum_card::Trigger::first_discards) {
            return Ok(s.first_discards_of(t, filter, player, cards));
        }
        return Ok(s
            .counted(
                t,
                crate::state::Count::CardsDiscarded,
                vellum_card::Span::ThisTurn,
                player,
            )
            .to_i64()
            == i64::from(s.unstacked(cards).count()));
    }
    // The count already holds the tokens of this event, so it is the first where there are no
    // others. A stack of tokens counts each of them.
    if let MatchedEvent::Tokens { controller, tokens } = *e {
        let count = crate::state::Count::TokensMade;
        let made = s.counted(t, count, vellum_card::Span::ThisTurn, controller);
        let now = s.each_token(tokens).count();
        return Ok(u64::try_from(made.to_i64()).is_ok_and(|made| made <= now));
    }
    if let MatchedEvent::Cycled { player, .. } = *e {
        return Ok(s
            .counted(
                t,
                crate::state::Count::CardsCycled,
                vellum_card::Span::ThisTurn,
                player,
            )
            .to_i64()
            == 1);
    }
    // The first of several investigations or surveils of one resolution alone: each is matched as
    // it is done.
    if let MatchedEvent::Acted { act, player, .. } = *e
        && let Some(count) = crate::state::Count::of_act(act)
    {
        return Ok(s
            .counted(t, count, vellum_card::Span::ThisTurn, player)
            .to_i64()
            == 1);
    }
    if let MatchedEvent::Targeted { object, .. } = *e
        && let Some(trigger) = super::ability(t, of).trigger()
        && trigger.event.targets_with_either()
    {
        let you = of.controller.seat();
        return Ok(!Seat::ALL
            .into_iter()
            .any(|by| s.is_for(&trigger.whose, by, you) && s.targeted_by(object.slot, by)));
    }
    if let Some(least) = super::ability(t, of).first_attack_with_power() {
        return Ok(!s.attacked_with_total_power_earlier(t, of.controller.seat(), least));
    }
    first_this_turn(s, of)
}
