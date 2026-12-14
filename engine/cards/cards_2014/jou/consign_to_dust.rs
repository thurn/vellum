// Generated from the card store by `just card header`: notes go below the end marker.
//! Consign to Dust {2}{G}
//! Instant
//!
//! Strive — This spell costs {2}{G} more to cast for each target beyond the first.
//! Destroy any number of target artifacts and/or enchantments.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConsignToDust
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::PerExtraTarget(&mana("{2}{G}")),
        ))
        .on_the_stack()
        .strive(),
        Ability::spell()
            .target(
                &TargetSpec::permanent(Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)))
                    .range(0, u8::MAX),
            )
            .effect(&destroy(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CONSIGN: &str = Card::ConsignToDust;

    pub const SCENARIOS: &[Scenario] = &[
        // "Destroy" lets a regeneration shield replace the destruction (see CR 701.19a): the
        // shielded artifact creature stays, tapped.
        Scenario::new("Consign to Dust lets an artifact creature with a shield regenerate")
            .hand(P0, &[CONSIGN, Prop::Regeneration])
            .battlefield(
                P0,
                &[
                    Prop::ColorlessCreature,
                    Card::Plains,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .actions(&[
                ME.casts(Prop::Regeneration),
                Resolve,
                ME.casts(CONSIGN),
                ME.target_count(1),
                Resolve,
                ME.controls(Prop::ColorlessCreature, 1),
                ME.tapped(Prop::ColorlessCreature, 1),
            ]),
        // Zero targets is legal, and costs only the mana cost.
        Scenario::new("Consign to Dust cast with no targets costs {2}{G}")
            .hand(P0, &[CONSIGN])
            .battlefield(P0, &[Card::Forest; 4])
            .battlefield(P1, &[Prop::Artifact])
            .actions(&[
                ME.casts(CONSIGN),
                ME.target_count(0),
                ME.tapped(Card::Forest, 3),
                Resolve,
                THEM.controls(Prop::Artifact, 1),
            ]),
    ];
}
