// Generated from the card store by `just card header`: notes go below the end marker.
//! Decadent Dragon {2}{R}{R}
//! Creature — Dragon, 4/4
//!
//! Flying, trample
//! Whenever this creature attacks, create a Treasure token.
//!
//! Expensive Taste {2}{B}
//! Instant — Adventure
//!
//! Exile the top two cards of target opponent's library face down. You may look at and play those
//! cards for as long as they remain exiled.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
use vellum_card::SpecIx;

pub static CARD: CardDef = card_with_shape(
    Card::DecadentDragon,
    PrintedShape::DecadentDragon,
    &[
        Printed::DecadentDragon
            .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
            .abilities(&[whenever_attacks(&create_tokens(you(), &TREASURE, 1))]),
        Printed::ExpensiveTaste.abilities(&[Ability::spell()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                Effect::Keyword(&KeywordEffect::FaceDown(
                    FaceDownEffect::ExileFaceDownSeenBy {
                        cards: top_of_library(&Players::Target(SpecIx::new(0)), 2),
                        viewer: you(),
                    },
                )),
                permit_cast(
                    you(),
                    those(),
                    Duration::Indefinite,
                    CastTerms::PLAIN.played(),
                ),
            ]))]),
    ],
)
.creating(&[&TREASURE]);
