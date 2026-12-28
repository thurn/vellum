// Generated from the card store by `just card header`: notes go below the end marker.
//! Krosan Restorer {2}{G}
//! Creature — Human Druid, 1/2
//!
//! {T}: Untap target land.
//! Threshold — {T}: Untap up to three target lands. Activate only if there are seven or more cards
//! in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrosanRestorer
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&Effect::Untap(target())),
        Ability::activated(Cost::TAP)
            .only_if(&Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            ))
            .target(&TargetSpec::up_to(
                3,
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&Effect::Untap(target())),
    ])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .card();
