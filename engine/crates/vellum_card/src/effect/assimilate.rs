//! [`Effect::Assimilate`]: what the keyword action makes of a permanent, and of a card it puts
//! onto the battlefield.

use super::{Amount, Effect, Objects, Players, PutOnto};
use crate::characteristics::{Subtype, Types};
use crate::continuous::Modification;
use crate::counter::CounterKind;

/// What assimilating makes of a permanent already on the battlefield ([CR 701.72a]): "To
/// assimilate a permanent, gain control of it and put a +1/+1 counter on it. It becomes a Borg
/// artifact creature." The control change comes first, and [`ASSIMILATED`] is the rest.
///
/// [CR 701.72a]: https://yawgatog.com/resources/magic-rules/#R70172a
pub const ASSIMILATE_CHANGES: &[Modification] = &[
    Modification::Control,
    Modification::AddTypes(ASSIMILATED_TYPES),
    Modification::SetSubtype(Subtype::Borg),
];

/// "It becomes a Borg artifact creature", for as long as it stays on the battlefield. It keeps
/// its supertypes, its other card types and their subtypes, and loses its other creature types
/// ([CR 205.1b]): "Some effects state that an object becomes a “[creature type or types] artifact
/// creature”; these effects also allow the object to retain all of its prior card types and
/// subtypes other than creature types, but replace any existing creature types."
///
/// [CR 205.1b]: https://yawgatog.com/resources/magic-rules/#R2051b
pub const ASSIMILATED: &[Modification] = &[
    Modification::AddTypes(ASSIMILATED_TYPES),
    Modification::SetSubtype(Subtype::Borg),
];

const ASSIMILATED_TYPES: Types = Types::ARTIFACT.union(Types::CREATURE);

/// How assimilating puts a card that is not on the battlefield there ([CR 701.72b]): "put it onto
/// the battlefield under your control with a +1/+1 counter on it. It's a Borg artifact creature."
/// It enters with the counter and those types, so what asks about the permanent as it enters sees
/// both.
///
/// [CR 701.72b]: https://yawgatog.com/resources/magic-rules/#R70172b
pub const fn assimilated_onto(objects: Objects) -> PutOnto {
    PutOnto {
        objects,
        under: Some(Players::You),
        tapped: false,
        linked: false,
        attacking: None,
        counters: &[(CounterKind::PlusOne, Amount::Fixed(1))],
        changed: ASSIMILATED,
        attacking_if: None,
        counters_if: None,
    }
}

/// [`Effect::Assimilate`]: "assimilate [objects]", permanents or cards in another zone.
pub const fn assimilate(objects: Objects) -> Effect {
    Effect::Assimilate(objects)
}
