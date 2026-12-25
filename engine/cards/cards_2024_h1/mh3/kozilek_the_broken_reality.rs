// Generated from the card store by `just card header`: notes go below the end marker.
//! Kozilek, the Broken Reality {9}
//! Legendary Creature — Eldrazi, 9/9
//!
//! When you cast this spell, up to two target players each manifest two cards from their hands. For
//! each card manifested this way, you draw a card. (To manifest a card, put it onto the battlefield
//! face down as a 2/2 creature. Turn it face up any time for its mana cost if it's a creature
//! card.)
//! Other colorless creatures you control get +3/+2.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

/// "Manifest two cards from their hands", for one of the target players.
const MANIFEST_TWO: Effect = sequence(&[
    choose_cards_among(that_player(), hand_of(&Players::ThatPlayer), 2),
    Effect::Manifest(vellum_card::effect::Manifest {
        player: Players::ThatPlayer,
        cards: those(),
        way: vellum_card::FaceDownWay::Manifest,
    }),
]);

pub static CARD: CardDef = Printed::KozilekTheBrokenReality
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .target(&TargetSpec::player().range(0, 2))
            .effect(&sequence(&[
                for_each_player(Players::Target(SpecIx::new(0)), &MANIFEST_TWO),
                Effect::Draw {
                    player: Players::You,
                    count: Amount::Count(&Objects::Those),
                },
            ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                creature(),
                yours(),
                Filter::Colorless,
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(3, 2)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("each of two target players manifests two of three cards")
                .hand(
                    P0,
                    &[
                        Card::KozilekTheBrokenReality,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .hand(P1, &[Card::Plains, Card::Plains, Card::Plains])
                .battlefield(P0, &[Card::Forest; 9])
                .library(P0, &[Card::Swamp; 5])
                .actions(&[
                    ME.casts(Card::KozilekTheBrokenReality),
                    ME.target_count(2),
                    ME.targets_player(ME),
                    Resolve,
                    ME.has(Zone::Hand, Card::Swamp, 4),
                    ME.has(Zone::Hand, Card::Island, 1),
                    THEM.has(Zone::Hand, Card::Plains, 1),
                ]),
        ];
}
