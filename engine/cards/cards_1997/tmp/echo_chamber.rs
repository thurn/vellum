// Generated from the card store by `just card header`: notes go below the end marker.
//! Echo Chamber {4}
//! Artifact
//!
//! {4}, {T}: An opponent chooses target creature they control. Create a token that's a copy of that
//! creature. That token gains haste until end of turn. Exile the token at the beginning of the next
//! end step. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EchoChamber
    .abilities(&[
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::creature_of_opponents_choice_they_control())
            .effect(&sequence(&[
                create_copy(you(), target()),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHAMBER: &str = Card::EchoChamber;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Echo Chamber: the opponent is asked to choose")
            .battlefield(
                P0,
                &[
                    CHAMBER,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P1, &[Card::GrizzlyBears, Card::HillGiant])
            .actions(&[ME.activates(CHAMBER, 0)]),
        Scenario::new("Echo Chamber: the opponent chooses which of their creatures is copied")
            .battlefield(
                P0,
                &[
                    CHAMBER,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P1, &[Card::GrizzlyBears, Card::HillGiant])
            .actions(&[
                ME.activates(CHAMBER, 0),
                THEM.targets(Card::HillGiant),
                Resolve,
                ME.has(Zone::Battlefield, Card::HillGiant, 1),
            ]),
    ];
}
