//! What the client shows of a gift that is promised or not: the caption's words for the gift,
//! and the text of a spell without its gift line.
//!
//! See [CR 702.174a](https://yawgatog.com/resources/magic-rules/#R702174a), the promise, which
//! `vellum_rules::casting::gift` implements.

use vellum_card::render::render_gift;
use vellum_engine::card::{CastingKind, CastingOption, FaceIx};
use vellum_engine::table::Capability;
use vellum_engine::{CardId, GameTable, Layout, Observation, Opt, Zone};

use super::rules_text::printed_text;
use super::{Candidate, CandidateView, CastingCost, CastingName, ObjectId};

/// `rules`, or else the printed text of `card`'s face `face`, without the line that offers the
/// gift. None for a face without gift.
fn without_gift(
    t: &GameTable,
    card: impl CardId,
    face: FaceIx,
    rules: Option<&str>,
) -> Option<String> {
    let def = t.def(card);
    let offer = format!("Gift {}", render_gift(def.face(face))?);
    let printed = rules.is_none().then(|| printed_text(def.face_name(face)));
    let rules = rules.or(printed.as_ref()?.as_deref())?;
    let kept: Vec<_> = (rules.lines())
        .filter(|line| !line.starts_with(&offer))
        .collect();
    Some(kept.join("\n"))
}

/// The text of the spell in `slot` without its gift line, if it is on the stack and its gift
/// was not promised. The client dims the line that this text leaves out, as Arena does
/// (`yL8aHeztXdY 20:17.0`). `rules` is the text the spell shows otherwise, where that is not
/// the printed one.
pub(super) fn declined<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    rules: Option<&str>,
) -> Option<String> {
    if obs.object(slot).zone() != Zone::Stack || !t.can(Capability::CastResolutionTriggers) {
        return None;
    }
    let entry = (obs.stack().iter()).find(|e| e.spell().is_some_and(|spell| spell.slot == slot))?;
    let face = t.def(entry.card()).face(entry.face());
    let promised = (entry.costs().kinds(face, t.keyed_grants())).contains(CastingKind::Gift);
    if promised || !face.casting.contains(&CastingOption::Gift) {
        return None;
    }
    without_gift(t, entry.card(), entry.face(), rules)
}

/// Where the viewer may cast a spell with its gift promised or without, the copy of the spell
/// that promises none leaves the gift line out (`yL8aHeztXdY 20:15.7`).
pub(super) fn omit_from_choices<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    options: &[Opt<L>],
    candidates: &mut [CandidateView],
) {
    let gives = |costs: &[CastingCost]| costs.iter().any(|cost| cost.kind == CastingName::Gift);
    let promises: Vec<(ObjectId, u8)> = (candidates.iter())
        .filter_map(|candidate| match &candidate.option {
            Candidate::Cast {
                slot,
                face,
                casting_costs,
                ..
            } if gives(casting_costs) => Some((*slot, *face)),
            _ => None,
        })
        .collect();
    for (candidate, option) in candidates.iter_mut().zip(options) {
        if let Opt::Cast { slot, face, .. } = *option
            && promises.contains(&(ObjectId::of(slot), face.get()))
            && let Candidate::Cast { casting_costs, .. } = &candidate.option
            && !gives(casting_costs)
            && let Some(card) = obs.card(slot)
        {
            candidate.text = without_gift(t, card, face, candidate.text.as_deref());
        }
    }
}
