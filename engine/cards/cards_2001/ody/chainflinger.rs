// Generated from the card store by `just card header`: notes go below the end marker.
//! Chainflinger {3}{R}
//! Creature — Beast, 2/2
//!
//! {1}{R}, {T}: This creature deals 1 damage to any target.
//! Threshold — {2}{R}, {T}: This creature deals 2 damage to any target. Activate only if there are
//! seven or more cards in your graveyard.
// End of the generated card header.
// Provisional (unread 5a433620fba5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Chainflinger
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::TAP]))
            .only_if(&Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            ))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
    ])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .card();
