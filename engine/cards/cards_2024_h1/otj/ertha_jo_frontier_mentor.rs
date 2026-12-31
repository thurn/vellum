// Generated from the card store by `just card header`: notes go below the end marker.
//! Ertha Jo, Frontier Mentor {2}{R}{W}
//! Legendary Creature — Kor Advisor, 2/4
//!
//! When Ertha Jo enters, create a 1/1 red Mercenary creature token with "{T}: Target creature you
//! control gets +1/+0 until end of turn. Activate only as a sorcery."
//! Whenever you activate an ability that targets a creature or player, copy that ability. You may
//! choose new targets for the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MERCENARY: CardDef = Token::MercenaryToken
    .abilities(&[Ability::activated(Cost::TAP)
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))])
    .card();

pub static CARD: CardDef = Printed::ErthaJoFrontierMentor
    .abilities(&[
        when_enters(&create_tokens(you(), &MERCENARY, 1)),
        Ability::triggered(&Trigger::activates_targeting(
            you(),
            &Recipients::Both(Players::EachPlayer, permanents(creature())),
        ))
        .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .card()
    .creating(&[&MERCENARY]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Ertha Jo copies Bile Urchin's ability and gives it a new target")
            .interaction(&[Card::BileUrchin])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::BileUrchin, Card::ErthaJoFrontierMentor])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::activate(P0, Card::BileUrchin, 0),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 19,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 19,
                }),
            ]),
        Scenario::new("Ertha Jo does not copy Dwarven Miner's ability aimed at a land")
            .interaction(&[Card::DwarvenMiner, Card::Plateau, Card::TropicalIsland])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::DwarvenMiner,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::ErthaJoFrontierMentor,
                ],
            )
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::Plateau, Card::TropicalIsland])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::activate(P0, Card::DwarvenMiner, 0),
                Action::choose(P0, DecisionKind::Target, Card::Plateau),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Plateau"),
                    count: 1,
                }),
            ]),
    ];
}
