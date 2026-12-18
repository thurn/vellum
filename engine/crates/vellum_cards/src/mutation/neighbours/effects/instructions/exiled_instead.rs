//! Neighbouring values of [`Effect::ExiledInstead`]: other objects, and the other departure.

use vellum_card::{Departure, Effect, Objects};

use super::{Kind, objects};

pub(super) fn exiled_instead(
    which: Objects,
    of: Departure,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    for (name, objects) in objects(which) {
        add(
            Kind::EffectObjects,
            name,
            Effect::ExiledInstead { objects, of },
        );
    }
    let (name, other) = match of {
        Departure::Dying => ("if it would leave", Departure::Leaving),
        Departure::Leaving => ("if it would die this turn", Departure::Dying),
    };
    let changed = Effect::ExiledInstead {
        objects: which,
        of: other,
    };
    add(Kind::ReplacementEvent, name.to_owned(), changed);
}
