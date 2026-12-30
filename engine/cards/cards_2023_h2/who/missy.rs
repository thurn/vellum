// Generated from the card store by `just card header`: notes go below the end marker.
//! Missy {3}{U}{B}{R}
//! Legendary Creature — Time Lord Rogue, 4/5
//!
//! Whenever another nonartifact creature dies, return it to the battlefield under your control face
//! down and tapped. It's a 2/2 Cyberman artifact creature.
//! At the beginning of your end step, each opponent faces a villainous choice — Each artifact
//! creature you control deals 1 damage to that opponent, or you draw a card and chaos ensues.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Artifact creature you control".
const ARTIFACT_CREATURES: Objects = permanents(Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::Missy
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::Another(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Types(Types::ARTIFACT)),
                    ])),
                )
            },
        )
        .effect(&Effect::Keyword(&KeywordEffect::FaceDown(
            FaceDownEffect::ReturnFaceDownTappedAs(
                Objects::TriggeredOnIn(Zone::Graveyard),
                Players::You,
                FaceDownWay::TypedArtifactCreature(Subtype::Cyberman),
            ),
        ))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&for_each_player(
            Players::EachOpponent,
            &villainous_choice(
                that_player(),
                &[
                    damage_from(
                        ARTIFACT_CREATURES,
                        &Recipients::Players(that_player()),
                        Amount::Fixed(1),
                    ),
                    sequence(&[draw(you(), 1), Effect::Keyword(&KeywordEffect::ChaosEnsues)]),
                ],
            ),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MISSY: &str = Card::Missy;
    const BOLT: &str = Card::LightningBolt;

    const fn option(player: Player, n: u64) -> Action {
        player.answers(DecisionKind::Mode, Pick::Number { n })
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("an opponent's creature that dies returns face down and tapped under yours")
            .interaction(&[BOLT])
            .battlefield(P0, &[MISSY, Card::Mountain])
            .hand(P0, &[BOLT])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(BOLT),
                ME.targets(Prop::Vanilla),
                Resolve,
                Resolve,
                ME.face_down(Prop::Vanilla, 1),
                ME.tapped(Prop::Vanilla, 1),
                THEM.controls(Prop::Vanilla, 0),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 0),
            ]),
        Scenario::new("each artifact creature you control deals 1 damage to the opponent")
            .at(1, P0, TurnStep::PostcombatMain)
            .interaction(&[BOLT])
            .battlefield(P0, &[MISSY, Card::Mountain, Card::Mountain])
            .hand(P0, &[BOLT, BOLT])
            .battlefield(P1, &[Prop::Vanilla, Prop::GreenCreature])
            .actions(&[
                ME.casts(BOLT),
                ME.targets(Prop::Vanilla),
                Resolve,
                Resolve,
                ME.casts(BOLT),
                ME.targets(Prop::GreenCreature),
                Resolve,
                Resolve,
                advance_to(1, TurnStep::End),
                Resolve,
                option(THEM, 0),
                THEM.life(18),
            ]),
        Scenario::new("an opponent lets you draw and chaos ensues with no plane")
            .at(1, P0, TurnStep::PostcombatMain)
            .battlefield(P0, &[MISSY])
            .library(P0, &[Card::Island; 2])
            .actions(&[
                advance_to(1, TurnStep::End),
                Resolve,
                THEM.deciding(DecisionKind::Mode, 2),
                option(THEM, 1),
                ME.has_cards(Zone::Hand, 1),
                THEM.life(20),
                stack(0),
            ]),
        Scenario::new("each of two opponents makes their own choice")
            .at(1, P0, TurnStep::PostcombatMain)
            .seats(3)
            .battlefield(P0, &[MISSY])
            .library(P0, &[Card::Island; 3])
            .actions(&[
                advance_to(1, TurnStep::End),
                Resolve,
                option(THEM, 1),
                option(Player(P2), 1),
                ME.has_cards(Zone::Hand, 2),
            ]),
    ];
}
