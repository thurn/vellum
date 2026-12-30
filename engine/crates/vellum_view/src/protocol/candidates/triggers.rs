//! The candidates about triggered abilities that wait: putting one that has triggered on the stack, and
//! paying to stop a delayed one before it triggers. Also paying to end an effect, which is offered the
//! same way.

use vellum_engine::card::ManaCost;
use vellum_engine::{GameTable, Layout, Observation};
use vellum_messages::Msg;

use super::super::{Candidate, ObjectId, Side, name, side};
use super::{card_arg, card_label, mana_text};

/// Putting the waiting trigger at `index` on the stack.
pub(in crate::protocol) fn trigger<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    index: L::Index,
) -> (Msg, Candidate) {
    let trigger = obs.triggers()[Into::<usize>::into(index)];
    // With no source object the ordering prompt uses the label as the name
    // of the face, just as the stack uses the ability's name.
    let name = t.def(trigger.of.card).face_name(trigger.of.face);
    let label = if trigger.of.source.is_none() {
        card_label(Some(name))
    } else {
        Msg::prompt_candidate_trigger(name)
    };
    (
        label,
        Candidate::Trigger {
            index: index.into(),
            source: trigger.of.source.map(|r| ObjectId::of(r.slot)),
            ability: trigger.of.ability.number(),
        },
    )
}

/// Paying to stop the delayed ability at `index` of the game's waiting ones, "Pay {U}: stop
/// Quenchable Fire". Where another ability of the same card is about something else, one about a
/// permanent names it, so that the player can tell which damage they stop. Delayed abilities are
/// public, so any player may be told of one.
///
/// Or paying for the action that a card offers until end of turn, "{1}: Guardian Angel", which names
/// what it is about where the same card offers one about something else.
pub(super) fn cancel_delayed<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    index: L::Index,
) -> (Msg, Candidate) {
    let delayed = obs.shown().delayed();
    let vellum_engine::state::DelayedTrigger { of, info, .. } = delayed[Into::<usize>::into(index)];
    let face = t.def(of.card).face(of.face);
    let cost = (of.ability.of_face(face).trigger())
        .and_then(|trigger| trigger.cancel_cost)
        .unwrap_or(ManaCost::NONE);
    let mistakable = (delayed.iter()).any(|d| d.of.card == of.card && d.info.object != info.object);
    let index = index.into();
    if (of.ability.of_face(face).trigger())
        .is_some_and(vellum_engine::card::Trigger::is_paid_action)
    {
        let about = |info: &vellum_engine::state::TriggerInfo<L>| match info.object {
            Some(object) => Err(object),
            None => Ok(info.player()),
        };
        let mistakable =
            (delayed.iter()).any(|d| d.of.card == of.card && about(&d.info) != about(&info));
        let label = if mistakable {
            let target = match about(&info) {
                Err(object) => card_arg(name(t, obs, object.slot)),
                Ok(player) if side(obs, player) == Side::YOU => Msg::prompt_candidate_you().into(),
                Ok(_) => Msg::prompt_candidate_your_opponent().into(),
            };
            Msg::prompt_candidate_paid_action_on(mana_text(cost), face.name, target)
        } else {
            Msg::prompt_candidate_paid_action(mana_text(cost), face.name)
        };
        return (label, Candidate::CancelDelayed { index });
    }
    let label = match info.object.filter(|_| mistakable) {
        Some(object) => Msg::prompt_candidate_cancel_delayed_on(
            mana_text(cost),
            face.name,
            card_arg(name(t, obs, object.slot)),
        ),
        None => Msg::prompt_candidate_cancel_delayed(mana_text(cost), face.name),
    };
    (label, Candidate::CancelDelayed { index })
}

/// The cost and source of the effect at `index`, as in "{W} End this effect (Calming Licid)".
/// When copies enchant different permanents, name the host so the player can tell them apart.
pub(super) fn end_effect<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    index: L::Index,
) -> (Msg, Candidate) {
    let s = obs.shown();
    let effects = s.effects();
    let mark = &effects[Into::<usize>::into(index)];
    let ends = |mark| s.ended_for(t, mark);
    let cost = if let Some((rule, _)) = ends(mark)
        && let vellum_engine::card::Governed::EndedFor(cost) = t.rule(rule).what
    {
        cost
    } else {
        ManaCost::NONE
    };
    let host = |mark: &vellum_engine::state::ContinuousEffect<L>| {
        (mark.affected.as_object()).and_then(|on| s.object(on.slot).attached_to())
    };
    let mistakable = (effects.iter())
        .any(|e| e.source == mark.source && host(e) != host(mark) && ends(e) == ends(mark));
    let paid = mana_text(cost);
    let card = s.effect_card(t, index);
    let label = match host(mark).filter(|_| mistakable) {
        Some(host) => Msg::prompt_candidate_end_effect_on(paid, card, card_arg(name(t, obs, host))),
        None => Msg::prompt_candidate_end_effect(paid, card),
    };
    let index = index.into();
    (label, Candidate::EndEffect { index })
}
