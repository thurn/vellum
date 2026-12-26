// Generated from the card store by `just card header`: notes go below the end marker.
//! Selective Snare {X}{U}
//! Sorcery
//!
//! Return X target creatures of the creature type of your choice to their owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SelectiveSnare
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::Permanent,
            Filter::All(&[creature(), Filter::Chosen(ChosenKind::CreatureType)]),
        ))
        .effect(&return_to_hand(target()))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::The(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SNARE: &str = Card::SelectiveSnare;

    pub const SCENARIOS: &[Scenario] = &[
        // With an X of 2, a type that only one creature has is not offered: Goblin, Elf and Druid.
        Scenario::new("Selective Snare returns two Goblins and leaves the Elves")
            .interaction(&[Card::RagingGoblin, Card::GoblinWizard, Card::LlanowarElves])
            .battlefield(P0, &[Card::Island; 3])
            .hand(P0, &[SNARE])
            .battlefield(
                P1,
                &[
                    Card::RagingGoblin,
                    Card::GoblinWizard,
                    Card::LlanowarElves,
                    Card::LlanowarElves,
                ],
            )
            .actions(&[
                ME.casts(SNARE),
                ME.x(2),
                ME.deciding(DecisionKind::ChooseObject, 3),
                ME.chooses_named("Goblin"),
                ME.targets(Card::RagingGoblin),
                Resolve,
                THEM.has(Zone::Hand, Card::RagingGoblin, 1),
                THEM.has(Zone::Hand, Card::GoblinWizard, 1),
                THEM.controls(Card::LlanowarElves, 2),
            ]),
        Scenario::new("the creature type chosen for Selective Snare limits its target")
            .interaction(&[Card::RagingGoblin, Card::GoblinWizard])
            .battlefield(P0, &[Card::Island; 2])
            .hand(P0, &[SNARE])
            .battlefield(P1, &[Card::RagingGoblin, Card::GoblinWizard])
            .actions(&[
                ME.casts(SNARE),
                ME.x(1),
                ME.chooses_named("Wizard"),
                Resolve,
                THEM.has(Zone::Hand, Card::GoblinWizard, 1),
                THEM.controls(Card::RagingGoblin, 1),
            ]),
    ];
}
