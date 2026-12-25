// Generated from the card store by `just card header`: notes go below the end marker.
//! Barbarian Ring
//! Land
//!
//! {T}: Add {R}. This land deals 1 damage to you.
//! Threshold — {R}, {T}, Sacrifice this land: It deals 2 damage to any target. Activate only if
//! there are seven or more cards in your graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarbarianRing
    .abilities(&[
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(you(), ManaSet::one(ManaColor::Red)),
                deal_damage_to(you(), 1),
            ]),
        ),
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP, CostPart::SACRIFICE]))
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
