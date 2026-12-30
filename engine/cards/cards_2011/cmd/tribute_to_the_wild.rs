// Generated from the card store by `just card header`: notes go below the end marker.
//! Tribute to the Wild {1}{G}
//! Instant
//!
//! Each opponent sacrifices an artifact or enchantment of their choice.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TributeToTheWild
    .abilities(&[Ability::spell().effect(&sacrifice_chosen(
        each_opponent(),
        Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)),
        1,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::TributeToTheWild;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Tribute to the Wild makes each opponent choose what to sacrifice")
                .seats(3)
                .battlefield(P0, &[Card::Forest, Card::Forest])
                .hand(P0, &[CARD_NAME])
                .battlefield(P1, &[Prop::Artifact, Card::GloriousAnthem])
                .battlefield(P2, &[Prop::Artifact])
                .interaction(&[Card::GloriousAnthem])
                .actions(&[
                    ME.casts(CARD_NAME),
                    Resolve,
                    THEM.picks(Card::GloriousAnthem),
                    THEM.controls(Card::GloriousAnthem, 0),
                    THEM.controls(Prop::Artifact, 1),
                    Player(P2).controls(Prop::Artifact, 0),
                ]),
        ];
}
