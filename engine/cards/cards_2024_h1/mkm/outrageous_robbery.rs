// Generated from the card store by `just card header`: notes go below the end marker.
//! Outrageous Robbery {X}{B}{B}
//! Instant
//!
//! Target opponent exiles the top X cards of their library face down. You may look at and play
//! those cards for as long as they remain exiled. If you cast a spell this way, you may spend mana
//! as though it were mana of any type to cast it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OutrageousRobbery
    .abilities(&[Ability::spell()
        .effect(&sequence(&[
            Effect::Keyword(&KeywordEffect::FaceDown(
                FaceDownEffect::ExileFaceDownSeenBy {
                    cards: top_of_library_amount(&target_player(), &Amount::X),
                    viewer: you(),
                },
            )),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.played().any_mana(),
            ),
        ]))
        .target(&TargetSpec::opponent())])
    .card();
