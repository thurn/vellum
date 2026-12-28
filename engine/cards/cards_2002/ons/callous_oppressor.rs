// Generated from the card store by `just card header`: notes go below the end marker.
//! Callous Oppressor {1}{U}{U}
//! Creature — Octopus, 1/2
//!
//! You may choose not to untap this creature during your untap step.
//! As this creature enters, an opponent chooses a creature type.
//! {T}: Gain control of target creature that isn't of the chosen type for as long as this creature
//! remains tapped.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CallousOppressor
    .abilities(&[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::replacing(&Replacement::choose_by_opponent_as_enters(
            ChosenKind::CreatureType,
        )),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Chosen(ChosenKind::CreatureType)),
            ])))
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::WhileSource(SourceBound::TAPPED),
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Callous Oppressor steals a creature that is not of the chosen type")
                .interaction(&[Card::RagingGoblin, Card::LlanowarElves])
                .battlefield(P0, &[Card::Island; 3])
                .hand(P0, &[Card::CallousOppressor])
                .battlefield(P1, &[Card::RagingGoblin, Card::LlanowarElves])
                .actions(&[
                    ME.casts(Card::CallousOppressor),
                    Resolve,
                    THEM.chooses_named("Goblin"),
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.passes(),
                    THEM.done_attacking(),
                    advance_to(3, TurnStep::PrecombatMain),
                    ME.activates(Card::CallousOppressor, 2),
                    ME.targets(Card::LlanowarElves),
                    Resolve,
                    ME.controls(Card::LlanowarElves, 1),
                    THEM.controls(Card::RagingGoblin, 1),
                ]),
        ];
}
