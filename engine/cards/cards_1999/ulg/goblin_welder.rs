// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Welder {R}
//! Creature — Goblin Artificer, 1/1
//!
//! {T}: Choose target artifact a player controls and target artifact card in that player's
//! graveyard. If both targets are still legal as this ability resolves, that player simultaneously
//! sacrifices the artifact and returns the artifact card to the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinWelder
    .abilities(&[Ability::activated(Cost::TAP)
        .targeting(&[
            TargetSpec::permanent(Filter::Types(Types::ARTIFACT)),
            TargetSpec::one(TargetKind::GraveyardCard, Filter::Types(Types::ARTIFACT))
                .owned_by_controller_of_target(0),
        ])
        .effect(&Effect::SacrificeAndReturn {
            sacrifice: target(),
            give_back: nth_target(1),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WELDER: &str = Card::GoblinWelder;

    pub const SCENARIOS: &[Scenario] = &[
        // Two Welders name the same artifact. The second finds it gone and returns nothing.
        Scenario::new("The second of two Welders does nothing once the artifact has left")
            .battlefield(P0, &[WELDER, WELDER, Prop::Equipment])
            .graveyard(P0, &[Prop::Artifact])
            .actions(&[
                ME.activates(WELDER, 0),
                ME.activates(WELDER, 0),
                Resolve,
                ME.has(Zone::Graveyard, Prop::Equipment, 1),
                ME.controls(Prop::Artifact, 1),
                Resolve,
                ME.controls(Prop::Artifact, 1),
                ME.has(Zone::Graveyard, Prop::Equipment, 1),
            ]),
        // With three players, the card comes from the graveyard of the artifact's controller.
        Scenario::new("An opponent's artifact is exchanged for a card in that graveyard")
            .seats(3)
            .battlefield(P0, &[WELDER])
            .battlefield(P1, &[Prop::Equipment])
            .graveyard(P1, &[Prop::Artifact])
            .graveyard(P2, &[Prop::Artifact])
            .at(1, P0, TurnStep::PrecombatMain)
            .actions(&[
                ME.activates(WELDER, 0),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Equipment, 1),
                THEM.controls(Prop::Artifact, 1),
                ME.controls(Prop::Artifact, 0),
            ]),
        // The sacrifice can't happen, and the card still returns (see CR 609.3).
        Scenario::new("An artifact its controller can't be made to sacrifice stays")
            .interaction(&[Card::TajuruPreserver])
            .battlefield(P0, &[WELDER])
            .battlefield(P1, &[Card::TajuruPreserver, Prop::Equipment])
            .graveyard(P1, &[Prop::Artifact])
            .actions(&[
                ME.activates(WELDER, 0),
                Resolve,
                THEM.controls(Prop::Equipment, 1),
                THEM.controls(Prop::Artifact, 1),
            ]),
    ];
}
