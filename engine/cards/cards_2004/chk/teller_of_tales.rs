// Generated from the card store by `just card header`: notes go below the end marker.
//! Teller of Tales {3}{U}{U}
//! Creature — Spirit, 3/3
//!
//! Flying
//! Whenever you cast a Spirit or Arcane spell, you may tap or untap target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TellerOfTales
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Spirit),
            Filter::Subtype(Subtype::Arcane),
        ]),
    ))
    .target(&TargetSpec::creature())
    .effect(&may(
        you(),
        &if_else(
            Condition::Is(target(), Filter::Tapped),
            &Effect::Untap(target()),
            &Effect::Tap(target()),
        ),
    ))])
    .card();
