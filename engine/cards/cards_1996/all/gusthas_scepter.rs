// Generated from the card store by `just card header`: notes go below the end marker.
//! Gustha's Scepter {0}
//! Artifact
//!
//! {T}: Exile a card from your hand face down. You may look at it for as long as it remains exiled.
//! {T}: Return a card you own exiled with this artifact to your hand.
//! When you lose control of this artifact, put all cards exiled with this artifact into their
//! owner's graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GusthasScepter
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&sequence(&[
            choose(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Any),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Exile, Place::None),
            ),
            Effect::Keyword(&KeywordEffect::FaceDown(
                FaceDownEffect::ExileFaceDownLinkedSeenBy {
                    cards: those(),
                    viewer: you(),
                },
            )),
        ])),
        Ability::activated(Cost::TAP).effect(&sequence(&[
            choose(
                you(),
                matching(&exiled_with_this(), Filter::Owned(&Players::You)),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
        Ability::triggered(&Trigger::LOSES_CONTROL).effect(&put_into_graveyard(exiled_with_this())),
    ])
    .card();
