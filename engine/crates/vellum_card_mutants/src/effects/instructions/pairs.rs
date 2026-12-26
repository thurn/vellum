//! Neighbouring values of the instructions that name two objects, each changed alone: a fight and
//! an attachment.

use vellum_card::{Effect, Objects};

use super::super::super::operands::{objects_in, objects_of};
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

/// The neighbours of an [`Effect::Attach`].
pub(super) fn attach(which: Objects, to: Objects, add: &mut impl FnMut(Kind, String, Effect)) {
    objects_of(which, |objects| Effect::Attach { objects, to }, add);
    for (name, to) in objects_in(to, &|to| Effect::Attach { objects: which, to }) {
        add(
            Kind::EffectObjects,
            format!("to: {name}"),
            Effect::Attach { objects: which, to },
        );
    }
}
