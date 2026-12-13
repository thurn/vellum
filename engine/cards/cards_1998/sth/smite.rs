// Generated from the card store by `just card header`: notes go below the end marker.
//! Smite {W}
//! Instant
//!
//! Destroy target blocked creature.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Smite
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Blocked,
        ])))
        .effect(&destroy(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SKELETONS: &str = Card::DrudgeSkeletons;

    pub const SCENARIOS: &[Scenario] = &[
        // Smite allows regeneration: the shield saves the blocked Skeletons and removes them
        // from combat.
        Scenario::new("Smite allows its target to regenerate")
            .interaction(&[SKELETONS])
            .battlefield(P0, &[SKELETONS, Card::Swamp])
            .battlefield(P1, &[Prop::Vanilla, Card::Plains])
            .hand(P1, &[Card::Smite])
            .actions(&[
                ME.activates(SKELETONS, 0),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SKELETONS),
                ME.passes(),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                advance_to(1, TurnStep::DeclareBlockers),
                ME.passes(),
                THEM.casts(Card::Smite),
                THEM.has(Zone::Graveyard, Card::Smite, 1),
                ME.controls(SKELETONS, 1),
                ME.attacking(SKELETONS, 0),
            ]),
    ];
}
