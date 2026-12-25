// Generated from the card store by `just card header`: notes go below the end marker.
//! Scepter of Empires {3}
//! Artifact
//!
//! {T}: This artifact deals 1 damage to target player or planeswalker. It deals 3 damage instead if
//! you control artifacts named Crown of Empires and Throne of Empires.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScepterOfEmpires
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&if_else(
            Condition::All(&[
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        Filter::Named("Crown of Empires"),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        Filter::Named("Throne of Empires"),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
            ]),
            &deal_damage_to_any_target(3),
            &deal_damage_to_any_target(1),
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .flavor_words(&[FlavorWord::instead_last(0, "")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Scepter of Empires deals 1 damage with only Throne of Empires")
            .interaction(&[Card::ThroneOfEmpires])
            .battlefield(P0, &[Card::ScepterOfEmpires, Card::ThroneOfEmpires])
            .actions(&[
                ME.activates(Card::ScepterOfEmpires, 0),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(19),
            ]),
        Scenario::new("Scepter of Empires deals 3 damage with Crown and Throne of Empires")
            .interaction(&[Card::CrownOfEmpires, Card::ThroneOfEmpires])
            .battlefield(
                P0,
                &[
                    Card::ScepterOfEmpires,
                    Card::CrownOfEmpires,
                    Card::ThroneOfEmpires,
                ],
            )
            .actions(&[
                ME.activates(Card::ScepterOfEmpires, 0),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
            ]),
    ];
}
