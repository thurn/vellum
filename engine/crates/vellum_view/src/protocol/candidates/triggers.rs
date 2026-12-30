//! The candidates about triggered abilities that wait: putting one that has triggered on the stack, and
//! paying to stop a delayed one before it triggers. Also paying to end an effect, which is offered the
//! same way.

use vellum_engine::card::ManaCost;
use vellum_engine::{GameTable, Layout, Observation};
use vellum_messages::Msg;

use super::super::{Candidate, ObjectId, name};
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
    let label = match info.object.filter(|_| mistakable) {
        Some(object) => Msg::prompt_candidate_cancel_delayed_on(
            mana_text(cost),
            face.name,
            card_arg(name(t, obs, object.slot)),
        ),
        None => Msg::prompt_candidate_cancel_delayed(mana_text(cost), face.name),
    };
    let index = index.into();
    (label, Candidate::CancelDelayed { index })
}

/// Paying to end the effect whose mark is at `index` of the game's effects, "Pay {W}: end Calming
/// Licid". Where another effect that the same card started is on a permanent attached to something
/// else, it names what this one is attached to, so that the player can tell which they end. Effects
/// are public.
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
