// Generated from the card store by `just card header`: notes go below the end marker.
//! Hurkyl, Master Wizard {1}{U}{U}
//! Legendary Creature — Human Wizard Advisor, 2/4
//!
//! At the beginning of your end step, if you've cast a noncreature spell this turn, reveal the top
//! five cards of your library. For each card type among noncreature spells you've cast this turn,
//! you may put a card of that type from among the revealed cards into your hand. Put the rest on
//! the bottom of your library in a random order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HurkylMasterWizard
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::CastSpellThisTurn(
                Players::You,
                &Filter::Not(&Filter::Types(Types::CREATURE)),
            ))
            .effect(&dig(
                you(),
                5,
                Taken::OneOfEachCastNoncreatureType,
                LibraryOrder::Random,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Hurkyl takes only cards matching card types of noncreature spells cast this turn",
        )
        .hand(P0, &[Prop::Equipment, Card::HurkylMasterWizard])
        .battlefield(
            P0,
            &[Card::Island, Card::Island, Card::Island, Card::Island],
        )
        .library(
            P0,
            &[
                Prop::Artifact,
                Prop::Sorcery,
                Prop::Instant,
                Prop::Vanilla,
                Card::Island,
                Prop::NonbasicLand,
            ],
        )
        .actions(&[
            ME.casts(Prop::Equipment),
            Resolve,
            ME.casts(Card::HurkylMasterWizard),
            Resolve,
            advance_to(1, TurnStep::End),
            Resolve,
            ME.picks_up_to(Prop::Artifact),
            ME.has(Zone::Hand, Prop::Artifact, 1),
            ME.has(Zone::Hand, Prop::Sorcery, 0),
            ME.has(Zone::Hand, Prop::Instant, 0),
            ME.has(Zone::Hand, Prop::Vanilla, 0),
            ME.has_cards(Zone::Library, 5),
            ME.library_top(&[Prop::NonbasicLand]),
        ]),
        Scenario::new("Hurkyl does not trigger when only an artifact creature was cast this turn")
            .hand(P0, &[Prop::ColorlessCreature, Card::HurkylMasterWizard])
            .battlefield(P0, &[Card::Island, Card::Island, Card::Island])
            .library(
                P0,
                &[
                    Prop::Artifact,
                    Prop::Sorcery,
                    Prop::Instant,
                    Prop::Vanilla,
                    Card::Island,
                ],
            )
            .actions(&[
                ME.casts(Prop::ColorlessCreature),
                Resolve,
                ME.casts(Card::HurkylMasterWizard),
                Resolve,
                advance_to(1, TurnStep::End),
                ME.has(Zone::Hand, Prop::Artifact, 0),
                ME.has_cards(Zone::Library, 5),
            ]),
        Scenario::new("Hurkyl takes an artifact creature as the artifact, and a sorcery beside it")
            .at(1, P0, TurnStep::PostcombatMain)
            .hand(P0, &[Prop::Equipment, Prop::Sorcery])
            .battlefield(P0, &[Card::HurkylMasterWizard, Card::Island, Card::Plains])
            .battlefield(P1, &[Prop::Vanilla])
            .library(
                P0,
                &[
                    Prop::ColorlessCreature,
                    Prop::UntargetedSpell,
                    Prop::Artifact,
                    Prop::Flier,
                    Card::Island,
                    Prop::NonbasicLand,
                ],
            )
            .actions(&[
                ME.casts(Prop::Sorcery),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.casts(Prop::Equipment),
                Resolve,
                advance_to(1, TurnStep::End),
                Resolve,
                ME.picks_up_to(Prop::ColorlessCreature),
                ME.picks_up_to(Prop::UntargetedSpell),
                ME.has_cards(Zone::Hand, 2),
                ME.has(Zone::Hand, Prop::Artifact, 0),
                ME.has_cards(Zone::Library, 4),
            ]),
        Scenario::new("Hurkyl takes a card of each type among the noncreature spells cast")
            .interaction(&[
                Card::DarksteelMonolith,
                Card::LightningBolt,
                Card::Shock,
                Card::SolRing,
            ])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(
                P0,
                &[Card::HurkylMasterWizard, Card::Island, Card::Mountain],
            )
            .hand(P0, &[Card::SolRing, Card::LightningBolt])
            .library(
                P0,
                &[
                    Card::DarksteelMonolith,
                    Card::Shock,
                    Card::GrizzlyBears,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::activate(P0, Card::Island, 0),
                Action::cast(P0, Card::SolRing),
                Action::answer(P0, DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
                Action::cast(P0, Card::LightningBolt),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::choose(P0, DecisionKind::ChooseUpTo, Card::DarksteelMonolith),
                Action::choose(P0, DecisionKind::ChooseUpTo, Card::Shock),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::Upkeep,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 17,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: Some(Card::DarksteelMonolith),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: Some(Card::Shock),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: Some(Card::GrizzlyBears),
                    count: 0,
                }),
            ]),
    ];
}
