// Generated from the card store by `just card header`: notes go below the end marker.
//! Narcolepsy {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! At the beginning of each upkeep, if enchanted creature is untapped, tap it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Narcolepsy
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .only_if(&Condition::Is(
                Objects::AttachedTo,
                Filter::Not(&Filter::Tapped),
            ))
            .effect(&Effect::Tap(Objects::AttachedTo)),
    ])
    .card();
