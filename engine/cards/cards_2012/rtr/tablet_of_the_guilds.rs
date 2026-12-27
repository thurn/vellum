// Generated from the card store by `just card header`: notes go below the end marker.
//! Tablet of the Guilds {2}
//! Artifact
//!
//! As this artifact enters, choose two colors.
//! Whenever you cast a spell, if it's at least one of the chosen colors, you gain 1 life for each
//! of the chosen colors it is.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TabletOfTheGuilds
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::TwoColors)),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Chosen(ChosenKind::Color),
        ))
        .effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::ChosenColorsOf(Objects::TriggeredOn),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TABLET: &str = Card::TabletOfTheGuilds;

    pub const SCENARIOS: &[Scenario] = &[
        // CR 608.2h: the ability reads the colors chosen for the Tablet, which has left.
        Scenario::new("It still gains 2 life when it is destroyed with its ability on the stack")
            .interaction(&[Card::GoblinLegionnaire, Card::Shatter])
            .battlefield(
                P0,
                &[Card::Mountain, Card::Mountain, Card::Plains, Card::Plains],
            )
            .hand(P0, &[TABLET, Card::GoblinLegionnaire])
            .battlefield(P1, &[Card::Mountain, Card::Mountain])
            .hand(P1, &[Card::Shatter])
            .actions(&[
                ME.casts(TABLET),
                Resolve,
                ME.chooses_color(Colors::RED),
                ME.chooses_color(Colors::WHITE),
                ME.casts(Card::GoblinLegionnaire),
                stack(2),
                THEM.casts(Card::Shatter),
                // Nobody can respond to Shatter, so it has resolved and the ability still waits.
                ME.has(Zone::Graveyard, TABLET, 1),
                stack(2),
                ME.life(20),
                Resolve,
                stack(1),
                ME.life(22),
                Resolve,
                ME.controls(Card::GoblinLegionnaire, 1),
            ]),
        Scenario::new("Each spell gains 1 life for each of the chosen colors it is")
            .interaction(&[Card::LightningBolt, Card::GoblinLegionnaire])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Plains,
                ],
            )
            .hand(P0, &[TABLET, Card::LightningBolt, Card::GoblinLegionnaire])
            .actions(&[
                ME.casts(TABLET),
                Resolve,
                ME.chooses_color(Colors::RED),
                ME.chooses_color(Colors::WHITE),
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                ME.life(21),
                Resolve,
                ME.casts(Card::GoblinLegionnaire),
                Resolve,
                ME.life(23),
                THEM.life(17),
            ]),
    ];
}
