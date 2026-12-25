// Generated from the card store by `just card header`: notes go below the end marker.
//! Skoa, Embermage {4}{R}{R}
//! Legendary Creature — Goblin Wizard, 4/4
//!
//! When Skoa enters, it deals 4 damage to any target.
//! Grandeur — Discard another card named Skoa, Embermage, Sacrifice two Mountains: Skoa deals 4
//! damage to any target.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkoaEmbermage
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(4)),
        Ability::activated(Cost::of_parts(&[
            CostPart::discard(Filter::Named("Skoa, Embermage")),
            CostPart::sacrifice_n(Filter::Subtype(Subtype::Mountain), 2),
        ]))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(4)),
    ])
    .flavor_words(&[FlavorWord::new(1, "Grandeur")])
    .card();
