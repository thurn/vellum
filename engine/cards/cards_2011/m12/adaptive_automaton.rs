// Generated from the card store by `just card header`: notes go below the end marker.
//! Adaptive Automaton {3}
//! Artifact Creature — Construct, 2/2
//!
//! As this creature enters, choose a creature type.
//! This creature is the chosen type in addition to its other types.
//! Other creatures you control of the chosen type get +1/+1.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdaptiveAutomaton
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::Chosen {
                kind: ChosenKind::CreatureType,
                set: false,
            }],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Chosen(ChosenKind::CreatureType),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AUTOMATON: &str = Card::AdaptiveAutomaton;
    const GOBLIN: &str = Card::RagingGoblin;
    const MILLIKIN: &str = Card::Millikin;

    pub const SCENARIOS: &[Scenario] = &[
        // Ruling: even though Adaptive Automaton is a Construct, other Constructs you control
        // don't get +1/+1 unless Construct was chosen; creatures of the chosen type do, and
        // Adaptive Automaton itself stays 2/2 ("Other creatures").
        Scenario::new("choosing Goblin buffs other Goblins and not another Construct")
            .interaction(&[GOBLIN, MILLIKIN])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    GOBLIN,
                    MILLIKIN,
                ],
            )
            .hand(P0, &[AUTOMATON])
            .actions(&[
                ME.casts(AUTOMATON),
                Resolve,
                ME.chooses_named("Goblin"),
                ME.pt(AUTOMATON, 2, 2),
                ME.pt(GOBLIN, 2, 2),
                ME.pt(MILLIKIN, 0, 1),
            ]),
        // The creatures are a Construct and a legendary Demon. The third choice
        // represents an absent creature type. Neither artifact nor legendary adds a choice.
        Scenario::new("Adaptive Automaton offers only creature types as it enters")
            .interaction(&[Card::Griselbrand])
            .battlefield(
                P0,
                &[Card::Griselbrand, Card::Swamp, Card::Swamp, Card::Swamp],
            )
            .hand(P0, &[AUTOMATON])
            .actions(&[
                ME.casts(AUTOMATON),
                Resolve,
                ME.deciding(DecisionKind::ChooseObject, 3),
                ME.chooses_named("Demon"),
                ME.has_subtype(AUTOMATON, Subtype::Demon, true),
                ME.pt(Card::Griselbrand, 8, 8),
                stack(0),
            ]),
    ];
}
