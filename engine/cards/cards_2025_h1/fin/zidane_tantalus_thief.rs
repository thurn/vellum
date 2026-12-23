// Generated from the card store by `just card header`: notes go below the end marker.
//! Zidane, Tantalus Thief {3}{R}{W}
//! Legendary Creature — Human Mutant Scout, 3/3
//!
//! When Zidane enters, gain control of target creature an opponent controls until end of turn.
//! Untap it. It gains lifelink and haste until end of turn.
//! Whenever an opponent gains control of a permanent from you, you create a Treasure token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::ZidaneTantalusThief
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&sequence(&[
                modify(target(), &[Modification::Control], Duration::EndOfTurn),
                Effect::Untap(target()),
                modify(
                    target(),
                    &[Modification::AddKeywords(
                        Keywords::LIFELINK.union(Keywords::HASTE),
                    )],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::triggered(&Trigger::control_changes(
            Subject::A(Filter::Any),
            Players::EachOpponent,
            Players::You,
        ))
        .effect(&create_tokens(you(), &TREASURE, 1)),
    ])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ZIDANE: &str = Card::ZidaneTantalusThief;
    const TREASURE_TOKEN: &str = "Treasure Token";

    pub const SCENARIOS: &[Scenario] = &[
        // The Treasure pays {W} for the artifact in hand.
        Scenario::new("Zidane makes a Treasure when an opponent takes an Equipment")
            .interaction(&[Card::StolenUniform])
            .hand(P0, &[Prop::Artifact])
            .battlefield(P0, &[ZIDANE, Prop::Equipment])
            .hand(P1, &[Card::StolenUniform])
            .battlefield(P1, &[Prop::Shielded, Card::Island])
            .actions(&[
                THEM.casts(Card::StolenUniform),
                Resolve,
                THEM.controls(Prop::Equipment, 1),
                ME.controls(TREASURE_TOKEN, 1),
                THEM.controls(TREASURE_TOKEN, 0),
                ME.casts(Prop::Artifact),
                ME.controls(TREASURE_TOKEN, 0),
                ME.mana(ManaColor::White, 0),
            ]),
    ];
}
