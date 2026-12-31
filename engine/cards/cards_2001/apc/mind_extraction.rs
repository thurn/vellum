// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Extraction {2}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Target player reveals their hand and discards all cards of each of the sacrificed creature's
//! colors.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindExtraction
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            discard_cards(cards_in(
                Zone::Hand,
                &target_player(),
                Filter::SharesColorWithObjects(&Objects::Paid(CostAction::Sacrifice)),
            )),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Mind Extraction discards the cards of the sacrificed creature's color")
                .interaction(&[Card::GiantGrowth, Card::LightningBolt])
                .battlefield(
                    P0,
                    &[Card::Swamp, Card::Swamp, Card::Swamp, Card::GrizzlyBears],
                )
                .hand(P0, &[Card::MindExtraction])
                .hand(P1, &[Card::GiantGrowth, Card::LightningBolt])
                .actions(&[
                    ME.casts(Card::MindExtraction),
                    ME.targets_player(THEM),
                    Resolve,
                    THEM.has(Zone::Graveyard, Card::GiantGrowth, 1),
                    THEM.has(Zone::Hand, Card::LightningBolt, 1),
                ]),
        ];
}
