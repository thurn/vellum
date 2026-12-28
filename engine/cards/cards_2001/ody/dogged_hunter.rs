// Generated from the card store by `just card header`: notes go below the end marker.
//! Dogged Hunter {2}{W}
//! Creature — Human Nomad, 1/1
//!
//! {T}: Destroy target creature token.
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DoggedHunter
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Token]),
        ))
        .effect(&destroy(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HUNTER: &str = Card::DoggedHunter;

    pub const SCENARIOS: &[Scenario] = &[
        // Only a token can be targeted: the other creature stays.
        Scenario::new("destroys a creature token and no other creature")
            .battlefield(P0, &[HUNTER])
            .battlefield(P1, &[Prop::Vanilla])
            .permanents(P1, &[Permanent::token("Myr Token")])
            .hand(P1, &[Card::MyrMatrix])
            .interaction(&[Card::MyrMatrix])
            .actions(&[
                ME.activates(HUNTER, 0),
                Resolve,
                THEM.controls("Myr Token", 0),
                THEM.controls(Prop::Vanilla, 1),
            ]),
    ];
}
