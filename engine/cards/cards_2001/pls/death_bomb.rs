// Generated from the card store by `just card header`: notes go below the end marker.
//! Death Bomb {3}{B}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Destroy target nonblack creature. It can't be regenerated. Its controller loses 2 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathBomb
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[creature(), Filter::Not(&Filter::Colors(Colors::BLACK))]),
        ))
        .effect(&sequence(&[
            destroy_without_regeneration(target()),
            lose_life(controller_of(target()), 2),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
