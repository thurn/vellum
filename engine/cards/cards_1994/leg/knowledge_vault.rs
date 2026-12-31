// Generated from the card store by `just card header`: notes go below the end marker.
//! Knowledge Vault {4}
//! Artifact
//!
//! {2}, {T}: Exile the top card of your library face down.
//! {0}: Sacrifice this artifact. If you do, discard your hand, then put all cards exiled with this
//! artifact into their owner's hand.
//! When this artifact leaves the battlefield, put all cards exiled with it into their owner's
//! graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnowledgeVault
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&Effect::Keyword(
            &KeywordEffect::FaceDown(FaceDownEffect::ExileFaceDownLinked(top_of_library(
                &you(),
                1,
            ))),
        )),
        Ability::activated(Cost::mana(mana("{0}"))).effect(&sequence(&[
            sacrifice(this()),
            if_then(
                Condition::Did,
                &sequence(&[
                    Effect::Discard {
                        player: you(),
                        count: Amount::Count(&hand_of(&Players::You)),
                    },
                    return_to_hand(exiled_with_this()),
                ]),
            ),
        ])),
        Ability::triggered(&Trigger::LEAVES).effect(&put_into_graveyard(exiled_with_this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
