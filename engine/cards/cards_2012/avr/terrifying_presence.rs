// Generated from the card store by `just card header`: notes go below the end marker.
//! Terrifying Presence {1}{G}
//! Instant
//!
//! Prevent all combat damage that would be dealt by creatures other than target creature this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TerrifyingPresence
    .abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
        &prevent_all_combat_damage(
            permanents(Filter::All(&[
                creature(),
                Filter::Not(&Filter::OneOf(&target())),
            ])),
            PreventSide::By,
        ),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PRESENCE: &str = Card::TerrifyingPresence;

    pub const SCENARIOS: &[Scenario] = &[
        // Only the creature the spell targets deals its combat damage.
        Scenario::new("Terrifying Presence lets only the target deal combat damage")
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P0, &[PRESENCE])
            .battlefield(P0, &[Card::Forest, Card::Forest])
            .battlefield(P1, &[Prop::Vanilla, Card::GrizzlyBears])
            .library(P0, &[Card::Plains])
            .library(P1, &[Card::Plains])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.passes(),
                THEM.attacks_with(Prop::Vanilla),
                THEM.attacks_with(Card::GrizzlyBears),
                ME.casts(PRESENCE),
                ME.targets(Card::GrizzlyBears),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(18),
            ]),
    ];
}
