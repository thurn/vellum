// Generated from the card store by `just card header`: notes go below the end marker.
//! Leader, Super-Genius {2}{U}{U}
//! Legendary Creature — Gamma Scientist Villain, 1/3
//!
//! If a creature you control would connive, instead you draw a card, then that creature connives.
//! At the beginning of combat on your turn, target creature you control connives. (Draw a card,
//! then discard a card. If you discarded a nonland card, put a +1/+1 counter on that creature.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeaderSuperGenius
    .abilities(&[
        Ability::replacing(&Replacement::draws_before_conniving(
            &creature_you_control(),
            1,
        )),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&Effect::Keyword(&KeywordEffect::Connive {
                objects: target(),
                count: Amount::Fixed(1),
            })),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Leader draws an extra card as Silvercoat Lion connives")
                .interaction(&[Card::SilvercoatLion, Card::LightningBolt])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::LeaderSuperGenius, Card::SilvercoatLion])
                .hand(P0, &[Card::LightningBolt])
                .library(P0, &[Card::Island; 5])
                .actions(&[
                    Action::choose(P0, DecisionKind::Target, Card::SilvercoatLion),
                    Action::choose(P0, DecisionKind::ChooseObject, Card::LightningBolt),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::DeclareAttackers,
                    },
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: Card::SilvercoatLion,
                        kind: CounterKind::PlusOne,
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Hand,
                        card: None,
                        count: 2,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Lightning Bolt"),
                        count: 1,
                    }),
                ]),
        ];
}
