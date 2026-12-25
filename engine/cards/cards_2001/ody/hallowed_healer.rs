// Generated from the card store by `just card header`: notes go below the end marker.
//! Hallowed Healer {2}{W}
//! Creature — Human Cleric, 1/1
//!
//! {T}: Prevent the next 2 damage that would be dealt to any target this turn.
//! Threshold — {T}: Prevent the next 4 damage that would be dealt to any target this turn. Activate
//! only if there are seven or more cards in your graveyard.
// End of the generated card header.
// Provisional (unread a10b0c3b6e1c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::HallowedHealer
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::any_target())
            .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 2)),
        Ability::activated(Cost::TAP)
            .only_if(&Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            ))
            .target(&TargetSpec::any_target())
            .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 4)),
    ])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .card();
