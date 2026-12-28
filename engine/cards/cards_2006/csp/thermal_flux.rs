// Generated from the card store by `just card header`: notes go below the end marker.
//! Thermal Flux {U}
//! Instant
//!
//! Choose one —
//! • Target nonsnow permanent becomes snow until end of turn.
//! • Target snow permanent isn't snow until end of turn.
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThermalFlux
    .abilities(&[
        Ability::modal(
            &Modal::choose_one(&[
                Mode::new(
                    &modify(
                        target(),
                        &[Modification::AddSupertypes(Supertypes::SNOW)],
                        Duration::EndOfTurn,
                    ),
                    &[TargetSpec::permanent(Filter::Not(&Filter::Supertypes(
                        Supertypes::SNOW,
                    )))],
                ),
                Mode::new(
                    &modify(
                        target(),
                        &[Modification::RemoveSupertypes(Supertypes::SNOW)],
                        Duration::EndOfTurn,
                    ),
                    &[TargetSpec::permanent(Filter::Supertypes(Supertypes::SNOW))],
                ),
            ])
            .sharing(&delay(1)),
        ),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .card();
