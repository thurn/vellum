//! What the client shows of a cost that collects evidence: the total mana value the viewer could
//! collect beside the N it needs, and the text of a spell cast without collecting any.
//!
//! See [CR 701.59a](https://yawgatog.com/resources/magic-rules/#R70159a), which
//! `vellum_rules::casting::parts::totals` implements.

use vellum_engine::card::{Ability, AbilityKind, CastingOption, Castings, CostPart, FaceIx};
use vellum_engine::table::Capability;
use vellum_engine::{GameTable, Layout, Observation, Opt, SlotId as _, Zone};
use vellum_protocol::protocol::EvidenceView;

use super::rules_text::printed_text;
use super::{Candidate, CandidateView, CastingCost, CastingName, ObjectId};

/// The N of the first of `parts` that collects evidence N.
fn needed<'a>(parts: impl IntoIterator<Item = &'a CostPart>) -> Option<u8> {
    parts.into_iter().find_map(CostPart::evidence)
}

/// The total mana value of the cards the viewer could exile to pay for the card in `slot`,
/// beside `need`. A card cast from the graveyard has left it, so it can't pay for itself.
fn against<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    need: u8,
) -> EvidenceView {
    let total = (obs.graveyard(obs.viewer()).iter())
        .filter(|&&card| card != slot && obs.shown().card_behind(card).is_some())
        .fold(0_u64, |total, &card| {
            total.saturating_add(obs.shown().mana_value(t, card))
        });
    EvidenceView { total, need }
}

/// The evidence of the card in `slot` ([`super::ObjectRecord::evidence`]). Evidence of the
/// permanents a spell targets has no N until they are chosen, so such a card shows none. A game
/// in which no cost collects evidence pays one capability test.
pub(super) fn of<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> Option<EvidenceView> {
    if !t.can(Capability::CollectsEvidence) || !obs.knows(slot) {
        return None;
    }
    let object = obs.object(slot);
    let casts = |from_graveyard: bool| {
        let face = obs.shown().copiable(slot).face(t);
        let options = (face.casting.iter())
            .filter(move |option| option.from_graveyard() == from_graveyard)
            .flat_map(|option| option.parts());
        needed(face.additional_cost.iter().chain(options))
    };
    let need = match object.zone() {
        Zone::Hand if object.owner() == Some(obs.viewer()) => casts(false),
        Zone::Graveyard if object.owner() == Some(obs.viewer()) => casts(true),
        Zone::Battlefield
            if !object.is_phased_out()
                && !object.face().is_face_down()
                && obs.controller(slot) == obs.viewer() =>
        {
            (obs.shown().abilities(t, slot)).find_map(|(_, ability)| activation(ability))
        }
        _ => None,
    }?;
    Some(against(t, obs, slot, need))
}

/// The N of an activated ability whose cost collects evidence.
fn activation(ability: &Ability) -> Option<u8> {
    (ability.kind() == AbilityKind::Activated)
        .then(|| needed(ability.cost().parts()))
        .flatten()
}

/// The evidence that `candidate` collects as its cost, for the badge of its face in the choice
/// among a card's ways.
pub fn of_way<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    candidate: &Candidate,
) -> Option<EvidenceView> {
    if !t.can(Capability::CollectsEvidence) {
        return None;
    }
    let (slot, need) = match *candidate {
        Candidate::Cast {
            slot,
            face,
            ref costs,
            ..
        } => {
            let slot = L::Slot::from_num(slot.0)?;
            let face = FaceIx::of_index(face);
            if face.is_face_down() {
                return None;
            }
            let options = t.def(obs.card(slot)?).face(face).casting;
            let paid = costs.iter().filter_map(|&ix| options.get(usize::from(ix)));
            (slot, needed(paid.flat_map(|option| option.parts()))?)
        }
        Candidate::Activate {
            slot,
            ability,
            granted: false,
            merged: None,
        } => {
            let slot = L::Slot::from_num(slot.0)?;
            (slot, of_ability(t, obs, slot, ability)?)
        }
        _ => return None,
    };
    Some(against(t, obs, slot, need))
}

/// The N of ability `index` of the face up of the object in `slot`, where its cost collects
/// evidence.
fn of_ability<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    index: u8,
) -> Option<u8> {
    let abilities = t
        .def(obs.card(slot)?)
        .face(obs.object(slot).face())
        .abilities;
    activation(abilities.get(usize::from(index))?)
}

/// What a cast of the card in `slot` that collects evidence costs, where a rule makes that differ
/// from its mana cost: "This spell costs {2} less to cast if evidence was collected."
pub(super) fn reduced<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    (face, costs): (FaceIx, Castings),
) -> Option<String> {
    let cost = vellum_engine::changed_cost_with(obs.shown(), t, obs.viewer(), slot, (face, costs))?;
    Some(vellum_card_text::mana_text(
        cost.map_generic(|n| u32::try_from(n).unwrap_or(u32::MAX)),
    ))
}

/// Where the viewer may cast a spell with evidence collected or without, the copy of the spell
/// that collects none leaves that line out (`vYdcbVfqAvQ 29:46`).
pub(super) fn omit_from_choices<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    options: &[Opt<L>],
    candidates: &mut [CandidateView],
) {
    if !t.can(Capability::CollectsEvidence) {
        return;
    }
    let collects =
        |costs: &[CastingCost]| costs.iter().any(|cost| cost.kind == CastingName::Evidence);
    let collected: Vec<(ObjectId, u8)> = (candidates.iter())
        .filter_map(|candidate| match &candidate.option {
            Candidate::Cast {
                slot,
                face,
                casting_costs,
                ..
            } if collects(casting_costs) => Some((*slot, *face)),
            _ => None,
        })
        .collect();
    for (candidate, option) in candidates.iter_mut().zip(options) {
        if let Opt::Cast { slot, face, .. } = *option
            && collected.contains(&(ObjectId::of(slot), face.get()))
            && let Candidate::Cast { casting_costs, .. } = &candidate.option
            && !collects(casting_costs)
            && let Some(card) = obs.card(slot)
        {
            let def = t.def(card);
            let offered = (def.face(face).casting.iter()).find_map(|option| match option {
                CastingOption::Evidence(n) => Some(*n),
                _ => None,
            });
            let printed = (candidate.text.is_none())
                .then(|| printed_text(def.face_name(face)))
                .flatten();
            let rules = candidate.text.as_deref().or(printed.as_deref());
            if let (Some(n), Some(rules)) = (offered, rules) {
                let line = format!("you may collect evidence {n}.");
                let kept: Vec<_> = (rules.lines()).filter(|l| !l.contains(&line)).collect();
                candidate.text = Some(kept.join("\n"));
            }
        }
    }
}
