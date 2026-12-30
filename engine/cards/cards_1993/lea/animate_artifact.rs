// Generated from the card store by `just card header`: notes go below the end marker.
//! Animate Artifact {3}{U}
//! Enchantment — Aura
//!
//! Enchant artifact
//! As long as enchanted artifact isn't a creature, it's an artifact creature with power and
//! toughness each equal to its mana value.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "As long as enchanted artifact isn't a creature". The condition is read in layer 4, before this
/// ability adds the creature type, and the later layers apply to the set it found then.
static NOT_A_CREATURE: Condition = Condition::Not(&Condition::Is(
    Objects::AttachedTo,
    Filter::Types(Types::CREATURE),
));

pub static CARD: CardDef = Printed::AnimateArtifact
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::ARTIFACT))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(NOT_A_CREATURE),
            modifications: &[
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetBasePt(
                    &Amount::ManaValue(Objects::Those),
                    &Amount::ManaValue(Objects::Those),
                ),
            ],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AURA: &str = Card::AnimateArtifact;
    const TOME: &str = Card::JayemdaeTome;
    const MARCH: &str = Card::MarchOfTheMachines;
    const THOPTER: &str = Prop::ColorlessCreature;
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Animate Artifact makes an artifact a creature as big as its mana value")
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, TOME])
            .hand(P0, &[AURA])
            .interaction(&[TOME])
            .actions(&[
                ME.casts(AURA),
                Resolve,
                ME.creature(TOME, true),
                ME.pt(TOME, 4, 4),
            ]),
        Scenario::new("Animate Artifact leaves the size of an artifact creature alone")
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, THOPTER])
            .hand(P0, &[AURA])
            .actions(&[ME.casts(AURA), Resolve, ME.pt(THOPTER, 0, 2)]),
        Scenario::new("Animate Artifact and March of the Machines agree on the size")
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, TOME,
                ],
            )
            .hand(P0, &[AURA, MARCH])
            .interaction(&[TOME, MARCH])
            .actions(&[
                ME.casts(AURA),
                Resolve,
                ME.casts(MARCH),
                Resolve,
                ME.creature(TOME, true),
                ME.pt(TOME, 4, 4),
            ]),
    ];
}
