// Generated from the card store by `just card header`: notes go below the end marker.
//! Salt Road Skirmish {3}{B}
//! Sorcery
//!
//! Destroy target creature. Create two 1/1 red Warrior creature tokens. They gain haste until end
//! of turn. Sacrifice them at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static WARRIOR: CardDef = Token::WarriorToken.card();

pub static CARD: CardDef = Printed::SaltRoadSkirmish
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                destroy(target()),
                create_tokens(you(), &WARRIOR, 2),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card()
    .creating(&[&WARRIOR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SKIRMISH: &str = Card::SaltRoadSkirmish;
    const TOKEN: &str = "Warrior Token";

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "Salt Road Skirmish sacrifices both of its Warriors at the next end step",
            )
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp])
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[SKIRMISH])
            .actions(&[
                ME.casts(SKIRMISH),
                ME.controls(TOKEN, 2),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(TOKEN, 0),
            ]),
        ];
}
