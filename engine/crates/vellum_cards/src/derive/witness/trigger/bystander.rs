//! Openings in which the event of a "this creature" trigger happens to another permanent, for
//! the events no earlier opening gives a bystander: transforming, and becoming blocked where the
//! trigger is one that an Equipment or Aura gives. A definition whose trigger listens to any
//! permanent then triggers where the card does not.
//!
//! Another permanent transforms too for a trigger that listens to any permanent, and the permanent
//! that the source is attached to for a trigger on it or a ban on its transforming.

use vellum_card::{
    Ability, CardDef, Face, Governed, Modification, Objects, Subject, Subtype, TriggerEvent,
    TurnStep,
};
use vellum_scenario::{Action, P0, Permanent};

use super::events::{add_mana_for, with_targets};
use super::{attached, equip_ability, has_subtype, source_name};
use crate::derive::play::Stimulus;
use crate::derive::position::{Place, TURN};
use crate::derive::recipe::Opening;
use crate::derive::witness::standing::only_untapped_blocker;
use crate::{names, props};

pub(in crate::derive) fn bystander_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut out = Vec::new();
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let face = def.face(ix);
        if (face.abilities.iter().filter_map(Ability::trigger))
            .any(|trigger| !trigger.delayed && trigger.event == TriggerEvent::Transforms)
        {
            out.extend(another_transforms(def, place, face));
        }
        if face.abilities.iter().any(about_a_transforming_host) {
            out.extend(attached_transforms(def, place, face));
        }
        if gives_blocked_trigger(face) {
            out.extend(another_is_blocked(def, place, face));
        }
    }
    out
}

fn triggers_on_this(ability: &Ability, event: fn(TriggerEvent) -> bool) -> bool {
    ability
        .trigger()
        .is_some_and(|t| !t.delayed && matches!(t.subject, Subject::This) && event(t.event))
}

/// Whether `ability` triggers as the permanent it is attached to transforms, or keeps it from
/// transforming.
fn about_a_transforming_host(ability: &Ability) -> bool {
    ability.trigger().is_some_and(|trigger| {
        trigger.event == TriggerEvent::Transforms && matches!(trigger.subject, Subject::AttachedTo)
    }) || ability
        .rule()
        .is_some_and(|rule| matches!(rule.what, Governed::Transform(Objects::AttachedTo)))
}

/// Whether `face` gives the permanent it is attached to a trigger on becoming blocked, such as
/// afflict.
fn gives_blocked_trigger(face: &Face) -> bool {
    let becomes_blocked = |event| {
        matches!(
            event,
            TriggerEvent::BecomesBlocked { .. } | TriggerEvent::BlocksOrBecomesBlocked { .. }
        )
    };
    face.abilities
        .iter()
        .filter_map(Ability::layer)
        .filter(|layer| layer.affected == Objects::AttachedTo)
        .flat_map(|layer| layer.modifications)
        .any(|modification| {
            matches!(modification, Modification::Grant(ix)
                if face.grants.get(ix.index())
                    .is_some_and(|granted| triggers_on_this(granted, becomes_blocked)))
        })
}

/// Player 0 transforms Chosen of Markov, whose back face has no abilities, by tapping it and a
/// Vampire. The source, already on the face with the trigger, stays as it is.
fn another_transforms(def: &'static CardDef, place: Place, face: &Face) -> Option<Opening> {
    let (transforms, vampire) = (names::CHOSEN_OF_MARKOV, names::VICIOUS_CONQUISTADOR);
    if [transforms, vampire].contains(&def.name) {
        return None;
    }
    let mut opening = Opening::new(def, place, "transform another permanent");
    with_targets(def, place, &mut opening, face.abilities);
    for card in [transforms, vampire] {
        opening.permanent(P0, card);
        opening.admit(def, card);
    }
    opening.stimuli.extend([
        Stimulus::Try(Action::activate(P0, transforms, 0)),
        Stimulus::Keep,
    ]);
    Some(opening)
}

/// Player 0 attaches the source to Chosen of Markov, then has the Chosen transform.
fn attached_transforms(def: &'static CardDef, place: Place, face: &Face) -> Option<Opening> {
    let (host, vampire) = (names::CHOSEN_OF_MARKOV, names::VICIOUS_CONQUISTADOR);
    if [host, vampire].contains(&def.name) {
        return None;
    }
    let aura = has_subtype(face, Subtype::Aura);
    let place = if aura { Place::Hand } else { place };
    let mut opening = Opening::new(def, place, "transform the attached permanent");
    for card in [host, vampire] {
        opening.permanent(P0, card);
        opening.admit(def, card);
    }
    if aura {
        add_mana_for(&mut opening, P0, def.name, 1);
        opening.cast(def, P0, def.name);
    } else {
        for _ in 0..3 {
            opening.permanent(P0, names::ISLAND);
        }
        let equip = Action::activate(P0, source_name(def, place), equip_ability(face)?);
        opening.stimuli.push(Stimulus::Try(equip));
    }
    opening.aim(P0, host);
    opening
        .stimuli
        .extend([Stimulus::Try(Action::activate(P0, host, 0)), Stimulus::Keep]);
    Some(opening)
}

/// The source is attached to a tapped creature, which can't attack, and the opponent's only
/// untapped creature can block the one that does.
fn another_is_blocked(def: &'static CardDef, place: Place, face: &Face) -> Option<Opening> {
    let mut opening = attached(
        def,
        place,
        face,
        "block another attacker while the attached creature stays back",
    )?;
    let mine = &mut opening.start.setup.players[P0.index()];
    let mut permanents = mine.permanents.to_vec();
    let host = permanents
        .iter_mut()
        .find(|p| p.card == props::GREEN_CREATURE.card)?;
    *host = host.tapped();
    mine.permanents = Vec::leak(permanents);
    opening.permanent(P0, props::GREEN_WHITE_CREATURE.card);
    only_untapped_blocker(def, &mut opening, Permanent::new(props::VANILLA.card));
    opening.stimuli.extend([
        Stimulus::PassUntil(TURN, TurnStep::EndOfCombat),
        Stimulus::Keep,
    ]);
    Some(opening)
}
