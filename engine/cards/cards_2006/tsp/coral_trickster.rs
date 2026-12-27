// Generated from the card store by `just card header`: notes go below the end marker.
//! Coral Trickster {1}{U}
//! Creature — Merfolk Rogue, 2/1
//!
//! Morph {U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time
//! for its morph cost.)
//! When this creature is turned face up, you may tap or untap target permanent.
// End of the generated card header.
// Provisional (unread 6c8cb5fcebeb, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoralTrickster
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&may(
            you(),
            &if_else(
                Condition::Is(target(), Filter::Tapped),
                &Effect::Untap(target()),
                &Effect::Tap(target()),
            ),
        ))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{U}")))])
    .card();
