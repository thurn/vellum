//! Permanent setups for spells that had no other generated scenario.

use std::collections::BTreeSet;

use vellum_card::{CardDef, ChoiceEffect, Effect, Filter, Node, TargetKind};
use vellum_engine::TurnStep;
use vellum_scenario::{Action, P0, P1, Permanent};

use crate::derive::play::Stimulus;
use crate::derive::position::{LAST_TURN, Place, distinguish_lands};
use crate::derive::recipe::Opening;
use crate::props;

/// Try a face-down creature on each side. The spell's targeting check determines which
/// player may control it.
pub(super) fn face_down_target(def: &'static CardDef) -> Vec<Opening> {
    let wanted = def.front().spell_ability().is_some_and(|ability| {
        ability.targets().iter().any(|spec| {
            let mut face_down = false;
            spec.filter.walk(&mut |node| {
                face_down |= matches!(node, Node::Filter(Filter::FaceDown));
            });
            spec.kind == TargetKind::Permanent && face_down
        })
    });
    if !wanted {
        return Vec::new();
    }
    [P0, P1]
        .into_iter()
        .map(|player| {
            let label = if player == P0 {
                "cast at your face-down creature"
            } else {
                "cast at an opponent's face-down creature"
            };
            let mut opening = Opening::new(def, Place::Hand, label);
            let setup = &mut opening.start.setup.players[player.index()];
            let target = Permanent::new(props::GREEN_CREATURE.card).face_down();
            setup.permanents = Vec::leak([setup.permanents, &[target]].concat());
            opening
                .stimuli
                .push(Stimulus::Try(Action::cast(P0, def.name)));
            opening
        })
        .collect()
}

/// An opposing creature attacks unblocked before the spell checks whether it damaged its
/// caster this turn.
pub(super) fn damaged_player_target(def: &'static CardDef) -> Option<Opening> {
    let wanted = def.front().spell_ability()?.targets().iter().any(|spec| {
        let mut damaged_player = false;
        spec.filter.walk(&mut |node| {
            damaged_player |= matches!(
                node,
                Node::Filter(
                    Filter::DealtDamageToYouThisTurn | Filter::DealtCombatDamageToYouThisTurn
                )
            );
        });
        spec.kind == TargetKind::Permanent && damaged_player
    });
    if !wanted {
        return None;
    }
    let mut opening = Opening::new(
        def,
        Place::Hand,
        "cast after an opponent's creature deals damage",
    );
    opening.start = opening.start.at(LAST_TURN, P1, TurnStep::BeginningOfCombat);
    opening.start.setup.players[P1.index()].permanents =
        Vec::leak(vec![Permanent::new(props::GREEN_CREATURE.card)]);
    opening.stimuli.extend([
        Stimulus::PassUntil(LAST_TURN, TurnStep::PostcombatMain),
        Stimulus::PassPriorityTo(P0),
        Stimulus::Try(Action::cast(P0, def.name)),
    ]);
    Some(opening)
}

/// A draft can ask about every permanent, including the lands that paid for the spell.
/// Give each permanent a distinct name so the script can answer even the last pick.
pub(super) fn draft_exiled(def: &'static CardDef) -> Option<Opening> {
    let drafts = def.front().spell_ability()?.data_effects().any(|effect| {
        effect.any(&|instruction| {
            matches!(
                instruction,
                Effect::Choice(ChoiceEffect::DraftExiled { .. })
            )
        })
    });
    if !drafts {
        return None;
    }
    let mut opening = Opening::new(def, Place::Hand, "draft distinct permanents from exile");
    let [mine, theirs, ..] = &mut opening.start.setup.players;
    let mut lands: Vec<_> = mine.permanents.iter().map(|p| p.card).collect();
    distinguish_lands(&mut lands);
    let mut used = BTreeSet::new();
    mine.permanents = Vec::leak(
        mine.permanents
            .iter()
            .zip(lands)
            .filter_map(|(p, card)| used.insert(card).then_some(Permanent { card, ..*p }))
            .collect(),
    );
    theirs.permanents = Vec::leak(
        theirs
            .permanents
            .iter()
            .copied()
            .filter(|p| used.insert(p.card))
            .collect(),
    );
    for card in used {
        opening.admit(def, card);
    }
    opening
        .stimuli
        .push(Stimulus::Try(Action::cast(P0, def.name)));
    Some(opening)
}
