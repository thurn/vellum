// Generated from the card store by `just card header`: notes go below the end marker.
//! Nomad Decoy {2}{W}
//! Creature — Human Nomad, 1/2
//!
//! {W}, {T}: Tap target creature.
//! Threshold — {W}{W}, {T}: Tap two target creatures. Activate only if there are seven or more
//! cards in your graveyard.
// End of the generated card header.
// Provisional (unread f93f3d1c3bda, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NomadDecoy
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
        Ability::activated(Cost::of(mana("{W}{W}"), &[CostPart::TAP]))
            .only_if(&Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            ))
            .target(&TargetSpec::exactly(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&Effect::Tap(target())),
    ])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .card();
