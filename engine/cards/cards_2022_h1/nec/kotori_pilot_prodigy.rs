// Generated from the card store by `just card header`: notes go below the end marker.
//! Kotori, Pilot Prodigy {1}{W}{U}
//! Legendary Creature — Moonfolk Pilot, 2/4
//!
//! Vehicles you control have crew 2.
//! At the beginning of combat on your turn, target artifact creature you control gains lifelink and
//! vigilance until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KotoriPilotProdigy
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Subtype(Subtype::Vehicle),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::AddKeywords(Keywords::LIFELINK),
                    Modification::AddKeywords(Keywords::VIGILANCE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .grants(&[Ability::crew(2)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KOTORI: &str = Card::KotoriPilotProdigy;
    const HEART: &str = Card::HeartOfKiran;

    pub const SCENARIOS: &[Scenario] = &[
        // Heart of Kiran prints crew 3, and the granted crew 2 is a second ability beside it.
        Scenario::new("Kotori alone crews a Heart of Kiran with the granted crew 2")
            .interaction(&[HEART])
            .battlefield(P0, &[KOTORI, HEART])
            .actions(&[
                ME.can_activate(HEART, true),
                ME.activates_granted(HEART, 0),
                Resolve,
                ME.pt(HEART, 4, 4),
                ME.tapped(KOTORI, 1),
            ]),
    ];
}
