//! Plays for modes whose targets or choices need more than the default position.

use vellum_card::{
    AbilityKind, Amount, CardDef, CounterEffect, CounterKind, Effect, FaceIx, Filter, Modal,
    ModeCount, Objects, TargetKind, Types, Zone,
};
use vellum_engine::DecisionKind;
use vellum_scenario::{P0, P1, Permanent, Pick};
use vellum_scenario_types::{ME, THEM};

use crate::derive::play::Stimulus;
use crate::derive::position::Place;
use crate::derive::recipe::Opening;
use crate::{names, props};

pub(super) fn openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    ward(def, out);
    let face = def.front();
    let Some(modal) = face.spell_ability().and_then(vellum_card::Ability::modes) else {
        return;
    };
    for (index, mode) in modal.modes.iter().enumerate() {
        let mut play = Opening::new(
            def,
            Place::Hand,
            format!("cast with choices for mode {index}"),
        );
        let mut changed = false;
        for target in mode.targets {
            if target.kind == TargetKind::GraveyardCard {
                changed |= play.graveyard_target(def, target.filter);
            }
        }
        match *mode.effect {
            // The ordinary walk answers each identical target question once.
            // Give later damage modes their own play against a surviving target
            // after the numbered scenarios that client recordings refer to.
            Effect::DealDamage { .. }
                if modal.choose == ModeCount::ONE
                    && !mode.targets.is_empty()
                    && modal.modes[..index]
                        .iter()
                        .any(|m| m.targets == mode.targets) =>
            {
                play.permanent(P1, names::INDOMITABLE_ANCIENTS);
                play.admit(def, names::INDOMITABLE_ANCIENTS);
                changed = true;
            }
            Effect::Counters(CounterEffect::RemoveCounters {
                count: Amount::Fixed(n),
                kind,
                ..
            }) => {
                // One more than the limit separates removing up to n from up to n + 1.
                let body = Permanent::new(names::INDOMITABLE_ANCIENTS)
                    .counters(kind.unwrap_or(CounterKind::PlusOne), n.saturating_add(1));
                let setup = &mut play.start.setup.players[P1.index()];
                setup.permanents = Vec::leak([setup.permanents, &[body]].concat());
                play.admit(def, body.card);
                changed = true;
            }
            Effect::Search {
                filter: Filter::Types(types),
                count: Amount::Fixed(n),
                ..
            } if n > 1 && types.contains(Types::CREATURE) => {
                let setup = &mut play.start.setup.players[P0.index()];
                setup.library = Vec::leak(
                    [
                        &[names::SAVANNAH_LIONS, names::EAGER_CADET][..],
                        setup.library,
                    ]
                    .concat(),
                );
                play.admit(def, names::SAVANNAH_LIONS);
                play.admit(def, names::EAGER_CADET);
                changed = true;
            }
            Effect::Sequence(
                [
                    Effect::Choose {
                        among:
                            Objects::InZoneOf {
                                zone: Zone::Hand, ..
                            },
                        ..
                    },
                    ..,
                ],
            ) => {
                // The other hand must also hold a candidate to expose an expanded choice.
                play.hand(P1, props::GREEN_CREATURE.card);
                changed = true;
            }
            _ => {}
        }
        // Announcing X separately for each mode keeps the ordinary run bound
        // from exhausting all its answers on the first pair of modes.
        let choose_x = face.cost.x > 0 && !modal.choose.is_range();
        if !changed && (!choose_x || index + 1 < usize::from(modal.choose.min)) {
            continue;
        }
        play.stimuli.push(Stimulus::Try(ME.casts(def.name)));
        choose_modes(def, modal, index, choose_x, &mut play);
        out.push(play);
    }
}

/// Choose the mode whose setup this play uses. For an X spell, fill out
/// a legal number of picks before announcing X.
fn choose_modes(def: &CardDef, modal: &Modal, index: usize, choose_x: bool, play: &mut Opening) {
    if !choose_x && modal.choose == ModeCount::ONE {
        play.stimuli.push(Stimulus::Aim(
            ME.answers(DecisionKind::Mode, Pick::Number { n: index as u64 }),
        ));
    }
    if choose_x {
        // The mode must already have a legal target before announcing X.
        if modal.modes[index]
            .targets
            .iter()
            .any(|t| t.kind == TargetKind::Permanent)
        {
            play.permanent(P1, names::ORNITHOPTER);
            play.admit(def, names::ORNITHOPTER);
        }
        let mut picks = vec![index];
        picks.extend(
            (0..modal.modes.len())
                .filter(|&i| i != index)
                .take(usize::from(modal.choose.min.saturating_sub(1))),
        );
        picks.sort_unstable();
        for i in picks {
            play.stimuli.push(Stimulus::Aim(
                ME.answers(DecisionKind::Mode, Pick::Number { n: i as u64 }),
            ));
        }
        play.stimuli.push(Stimulus::Aim(ME.x(2)));
    }
}

/// After a mode puts a card face down, spend all the opponent's mana to
/// target it. A cloaked creature has ward and a manifested one does not.
fn ward(def: &'static CardDef, out: &mut Vec<Opening>) {
    for (i, ability) in def.front().abilities.iter().enumerate() {
        let Some(modal) = ability.modes() else {
            continue;
        };
        if ability.kind() != AbilityKind::Activated {
            continue;
        }
        for (index, mode) in modal.modes.iter().enumerate() {
            if !matches!(mode.effect, Effect::Manifest(m) if matches!(m.cards, Objects::LibraryTop { .. }))
            {
                continue;
            }
            let mut play = Opening::new(
                def,
                Place::Battlefield(FaceIx::FRONT),
                "target a face-down creature",
            );
            let creature = props::GREEN_CREATURE.card;
            play.start.setup.players[P0.index()].library = &[props::GREEN_CREATURE.card];
            play.permanent(P1, names::PLAINS);
            play.stimuli.extend([
                Stimulus::Try(ME.activates(def.name, u8::try_from(i).expect("ability index"))),
                Stimulus::Aim(ME.answers(DecisionKind::Mode, Pick::Number { n: index as u64 })),
                Stimulus::PassPriorityTo(P1),
                Stimulus::Try(THEM.casts(props::REMOVAL.card)),
                Stimulus::Aim(THEM.targets(creature)),
            ]);
            out.push(play);
        }
    }
}
