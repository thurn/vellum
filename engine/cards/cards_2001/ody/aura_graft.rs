// Generated from the card store by `just card header`: notes go below the end marker.
//! Aura Graft {1}{U}
//! Instant
//!
//! Gain control of target Aura that's attached to a permanent. Attach it to another permanent it
//! can enchant.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Aura that's attached to a permanent": one that enchants a player is no target.
const ATTACHED_AURA: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Aura),
    Filter::AttachedTo(&permanents(Filter::Any)),
]);

pub static CARD: CardDef = Printed::AuraGraft
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(ATTACHED_AURA))
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::Indefinite),
            reattach_aura(target()),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Aura Graft moves an Aura to another creature")
            .interaction(&[Card::HolyStrength])
            .hand(P0, &[Card::HolyStrength, Card::AuraGraft])
            .battlefield(
                P0,
                &[Card::GrizzlyBears, Card::Plains, Card::Island, Card::Island],
            )
            .battlefield(P1, &[Card::GrizzlyBears, Prop::Flier])
            .actions(&[
                ME.casts(Card::HolyStrength),
                ME.targets(Card::GrizzlyBears),
                Resolve,
                ME.pt(Card::GrizzlyBears, 3, 4),
                ME.casts(Card::AuraGraft),
                Resolve,
                ME.picks(Card::GrizzlyBears),
                ME.pt(Card::GrizzlyBears, 2, 2),
                THEM.pt(Card::GrizzlyBears, 3, 4),
                ME.controls(Card::HolyStrength, 1),
            ]),
        Scenario::new("Aura Graft leaves an Aura that has nowhere else to go")
            .interaction(&[Card::HolyStrength])
            .hand(P0, &[Card::HolyStrength, Card::AuraGraft])
            .battlefield(
                P0,
                &[Card::GrizzlyBears, Card::Plains, Card::Island, Card::Island],
            )
            .actions(&[
                ME.casts(Card::HolyStrength),
                Resolve,
                ME.casts(Card::AuraGraft),
                Resolve,
                ME.pt(Card::GrizzlyBears, 3, 4),
                ME.controls(Card::HolyStrength, 1),
            ]),
    ];
}
