// Generated from the card store by `just card header`: notes go below the end marker.
//! Delraich {6}{B}
//! Creature — Horror, 6/6
//!
//! You may sacrifice three black creatures rather than pay this spell's mana cost.
//! Trample
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Delraich
    .keywords(Keywords::TRAMPLE)
    .casting(&[CastingOption::alternative(
        ManaCost::NONE,
        &[CostPart::sacrifice_n(
            Filter::All(&[creature(), Filter::Colors(Colors::BLACK)]),
            3,
        )],
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Delraich is cast without mana by sacrificing three black creatures")
                .interaction(&[
                    Card::BlackKnight,
                    Card::TyphoidRats,
                    Card::WalkingCorpse,
                    Card::DiregrafGhoul,
                ])
                .battlefield(
                    P0,
                    &[
                        Card::BlackKnight,
                        Card::TyphoidRats,
                        Card::WalkingCorpse,
                        Card::DiregrafGhoul,
                        Card::GrizzlyBears,
                    ],
                )
                .hand(P0, &[Card::Delraich])
                .actions(&[
                    Action::Cast {
                        player: P0,
                        card: Card::Delraich,
                        face: FaceIx::FRONT,
                        costs: Castings::only(0),
                    },
                    ME.picks(Card::BlackKnight),
                    ME.picks(Card::TyphoidRats),
                    ME.picks(Card::WalkingCorpse),
                    ME.controls(Card::Delraich, 1),
                    ME.controls(Card::DiregrafGhoul, 1),
                    ME.controls(Card::GrizzlyBears, 1),
                    ME.has(Zone::Graveyard, Card::WalkingCorpse, 1),
                ]),
        ];
}
