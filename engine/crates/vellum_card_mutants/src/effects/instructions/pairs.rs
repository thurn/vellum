//! Neighbouring values of the instructions that name two objects, each changed alone: a fight and
//! an attachment.

use vellum_card::{Effect, Objects, Stat};

use super::super::super::operands::{objects_in, objects_of, recipients};
use super::Kind;

/// The neighbours of an [`Effect::Fight`].
pub(super) fn fight(first: Objects, second: Objects, add: &mut impl FnMut(Kind, String, Effect)) {
    objects_of(first, |first| Effect::Fight(first, second), add);
    for (name, second) in objects_in(second, &|second| Effect::Fight(first, second)) {
        let second_name = format!("second: {name}");
        add(
            Kind::EffectObjects,
            second_name,
            Effect::Fight(first, second),
        );
    }
}

/// The neighbours of an [`Effect::MutualDamage`].
pub(super) fn mutual_damage(
    first: Objects,
    second: Objects,
    stat: Stat,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let with = |first, second, stat| Effect::MutualDamage {
        first,
        second,
        stat,
    };
    objects_of(first, |first| with(first, second, stat), add);
    for (name, second) in objects_in(second, &|second| with(first, second, stat)) {
        add(
            Kind::EffectObjects,
            format!("second: {name}"),
            with(first, second, stat),
        );
    }
    let other = if stat == Stat::Power {
        Stat::Toughness
    } else {
        Stat::Power
    };
    add(
        Kind::EffectObjects,
        "other stat".to_owned(),
        with(first, second, other),
    );
}

/// The neighbours of an [`Effect::Attach`] or an [`Effect::ReattachAura`].
pub(super) fn attach(effect: Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    let (which, to) = match effect {
        Effect::ReattachAura { aura } => {
            return objects_of(aura, |aura| Effect::ReattachAura { aura }, add);
        }
        Effect::Attach { objects, to } => (objects, to),
        Effect::AttachToPlayer { aura, player } => {
            objects_of(aura, |aura| Effect::AttachToPlayer { aura, player }, add);
            for (name, player) in recipients(player) {
                add(
                    Kind::EffectPlayers,
                    name,
                    Effect::AttachToPlayer { aura, player },
                );
            }
            return;
        }
        _ => unreachable!("an instruction that attaches"),
    };
    objects_of(which, |objects| Effect::Attach { objects, to }, add);
    for (name, to) in objects_in(to, &|to| Effect::Attach { objects: which, to }) {
        add(
            Kind::EffectObjects,
            format!("to: {name}"),
            Effect::Attach { objects: which, to },
        );
    }
}
