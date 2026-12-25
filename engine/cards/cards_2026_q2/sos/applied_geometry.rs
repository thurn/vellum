// Generated from the card store by `just card header`: notes go below the end marker.
//! Applied Geometry {2}{G}{U}
//! Sorcery
//!
//! Create a token that's a copy of target non-Aura permanent you control, except it's a 0/0 Fractal
//! creature in addition to its other types. Put six +1/+1 counters on it.
// End of the generated card header.
// Provisional (unread 325c90bf3921, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AppliedGeometry
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Not(&Filter::Subtype(Subtype::Aura)),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&sequence(&[
            create_copy_except(you(), target(), ExceptIx::new(0)),
            add_counters(those(), CounterKind::PlusOne, 6),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(0, 0),
        CopyChange::AddSubtype(Subtype::Fractal),
        CopyChange::AddCardTypes(Types::CREATURE),
    ])])
    .card();
