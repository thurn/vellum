// Generated from the card store by `just card header`: notes go below the end marker.
//! Haunt the Network {3}{U}{B}
//! Sorcery
//!
//! Choose target opponent. Create two 1/1 colorless Thopter artifact creature tokens with flying.
//! Then the chosen player loses X life and you gain X life, where X is the number of artifacts you
//! control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

/// "The number of artifacts you control."
const ARTIFACTS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    yours(),
])));

pub static CARD: CardDef = Printed::HauntTheNetwork
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            create_tokens(Players::You, &THOPTER, 2),
            Effect::LoseLife {
                player: target_player(),
                amount: ARTIFACTS,
            },
            Effect::GainLife {
                player: you(),
                amount: ARTIFACTS,
            },
        ]))])
    .card()
    .creating(&[&THOPTER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HAUNT: &str = Card::HauntTheNetwork;

    /// The two Thopters count toward X beside the artifact that was there.
    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the Thopters it creates count toward the life lost and gained")
                .battlefield(
                    P0,
                    &[
                        Card::Island,
                        Card::Island,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Prop::Artifact,
                    ],
                )
                .battlefield(P1, &[Prop::Artifact])
                .hand(P0, &[HAUNT])
                .actions(&[
                    ME.casts(HAUNT),
                    Resolve,
                    ME.controls("Thopter Token", 2),
                    THEM.life(17),
                    ME.life(23),
                ]),
        ];
}
