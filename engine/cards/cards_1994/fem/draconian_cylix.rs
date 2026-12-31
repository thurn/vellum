// Generated from the card store by `just card header`: notes go below the end marker.
//! Draconian Cylix {3}
//! Artifact
//!
//! {2}, {T}, Discard a card at random: Regenerate target creature.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DraconianCylix
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[CostPart::TAP, CostPart::discard_at_random(1)],
    ))
    .target(&TargetSpec::creature())
    .effect(&regenerate(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CYLIX: &str = Card::DraconianCylix;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Draconian Cylix discards as a cost and saves a creature from lethal damage",
    )
    .hand(P0, &[Card::Island])
    .battlefield(P0, &[CYLIX, Card::Swamp, Card::Swamp, Prop::Vanilla])
    .battlefield(P1, &[Prop::Flier])
    .actions(&[
        ME.activates(CYLIX, 0),
        ME.targets(Prop::Vanilla),
        ME.has(Zone::Graveyard, Card::Island, 1),
        Resolve,
        ME.passes(),
        ME.attacks_with(Prop::Vanilla),
        THEM.chooses(DecisionKind::Blocker, Prop::Flier),
        advance_to(1, TurnStep::PostcombatMain),
        ME.controls(Prop::Vanilla, 1),
        THEM.has(Zone::Graveyard, Prop::Flier, 1),
    ])];
}
