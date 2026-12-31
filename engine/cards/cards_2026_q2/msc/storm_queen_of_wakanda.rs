// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm, Queen of Wakanda {3}{G}{W}
//! Legendary Creature — Mutant Noble Hero, 4/5
//!
//! Flying
//! Whenever Storm attacks, until end of turn, another target attacking creature gains flying and
//! gets +X/+0, where X is Storm's power.
//! Whenever a creature with flying attacks you, Storm deals damage equal to her power to that
//! creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::StormQueenOfWakanda
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .where_x()
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[
                    Modification::AddKeywords(Keywords::FLYING),
                    Modification::pt_by(
                        &Amount::Power(Objects::This),
                        &Amount::Fixed(0),
                        PtSigns::Plus,
                    ),
                ],
                Duration::EndOfTurn,
            )),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Attacks,
            vellum_card::Subject::A(Filter::All(&[
                creature(),
                Filter::Keywords(Keywords::FLYING),
                Filter::AttackingPlayer(&Players::You),
            ])),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(that_card()),
            amount: Amount::Power(Objects::This),
        }),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("Storm damages a flying attacker")
        .interaction(&["Wind Drake"])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &["Storm, Queen of Wakanda"])
        .library(
            P0,
            &[
                "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                "Island", "Island", "Island", "Island",
            ],
        )
        .battlefield(P1, &["Wind Drake", "Grizzly Bears"])
        .library(
            P1,
            &[
                "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                "Island", "Island", "Island", "Island",
            ],
        )
        .actions(&[
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::pass(P1),
            Action::choose(P1, DecisionKind::Attacker, "Wind Drake"),
            Action::choose(P1, DecisionKind::Attacker, "Grizzly Bears"),
            Action::answer(P0, DecisionKind::Blocker, Pick::Done),
            Action::pass(P1),
            Action::AdvanceTo {
                turn: 2,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Graveyard,
                card: Some("Wind Drake"),
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P1,
                card: "Grizzly Bears",
                count: 1,
            }),
            Action::assert(Assertion::Life {
                player: P0,
                life: 18,
            }),
        ])];
}
